import 'dart:async';
import 'dart:convert';
import 'dart:io' show WebSocket;
import 'dart:math';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

import '../session/session_controller.dart';

/// A frame from the server: `type` names it (`chat.message`), `data` is its body.
@immutable
class LiveFrame {
  const LiveFrame(this.type, this.data);

  final String type;
  final Object? data;

  /// [data] as a JSON object, or `null` when it is something else.
  Map<String, Object?>? get object =>
      data is Map<String, Object?> ? data as Map<String, Object?> : null;
}

/// What a screen hears from the live connection.
class LiveListener {
  const LiveListener({this.frame, this.resync});

  final void Function(LiveFrame frame)? frame;

  /// The connection (re)opened: reload what the screen shows, since frames may have been missed
  /// while it was closed.
  final VoidCallback? resync;
}

/// Where the connection is, for a "Reconnecting…" line.
enum LiveState {
  /// No screen listens, the user is signed out or the app is in the background.
  idle,

  /// Asking for a ticket and opening the socket.
  connecting,
  open,

  /// It failed or the server let go; it tries again after a wait.
  waiting,

  /// A newer connection of the same user replaced it (`4008`); it opens again when the app is
  /// used again (back from the background, a new screen, or an account change).
  replaced,
}

/// One open socket, as the connection needs it. Tests give a fake one.
abstract interface class LiveSocket {
  /// The text frames; the stream ends when the socket closes.
  Stream<Object?> get messages;

  /// The close code once [messages] has ended (`null` without a close frame).
  int? get closeCode;

  Future<void> close(int code);
}

typedef LiveConnector = Future<LiveSocket> Function(Uri uri);

/// The app's one live connection (`/ws`, WBS-16.6): every screen that wants live updates listens
/// here and never opens its own socket. The rules come from `crates/realtime/CLAUDE.md`, the same
/// as the web app's `live.ts`.
///
/// - It is open while the user is signed in, the app is in the foreground and at least one
///   screen listens. It asks for a ticket (`POST /api/auth/ws-ticket` through the generated
///   client, so an expired access token is refreshed first) and connects with `/ws?ticket=…`.
/// - Every time it opens, the screens are asked to `resync`: delivery is best effort.
/// - Close codes: `4001` the session ended (Log in, "You've been logged out"), `4003` suspended
///   (the suspended screen), `4008` a sixth connection replaced it (open again when the app is
///   used again: back from the background, a new screen, or an account change); anything
///   else, also a failed ticket request, retries after a random 1–5 s, doubling up to 60 s.
/// - In the background the socket is closed (phones stop it anyway); coming back opens it again
///   and the screens resync.
class LiveConnection with WidgetsBindingObserver {
  LiveConnection({
    required this._session,
    required String baseUrl,
    required this._ticket,
    LiveConnector? connect,
    Random? random,
  }) : _baseUrl = Uri.parse(baseUrl),
       _connect = connect ?? _ioConnect,
       _random = random ?? Random() {
    _session.addListener(_sessionChanged);
  }

  static const firstWait = (Duration(seconds: 1), Duration(seconds: 5));
  static const longestWait = Duration(seconds: 60);

  /// How long it stays after the last screen stops listening, so moving between screens keeps
  /// it.
  static const linger = Duration(seconds: 1);

  final SessionController _session;
  final Uri _baseUrl;
  final Future<String> Function() _ticket;
  final LiveConnector _connect;
  final Random _random;

  final _listeners = <LiveListener>[];
  final _state = ValueNotifier(LiveState.idle);
  LiveSocket? _socket;
  StreamSubscription<Object?>? _subscription;
  bool _foreground = true;

  /// Failed attempts in a row: the next wait doubles with each.
  int _failures = 0;

  /// Bumped on every stop, so the answer of an older attempt is ignored.
  int _generation = 0;
  Timer? _retry;
  Timer? _linger;

  ValueListenable<LiveState> get state => _state;

  /// Listens to the live connection; returns the function that stops listening.
  VoidCallback listen(LiveListener listener) {
    _listeners.add(listener);
    _linger?.cancel();
    _wake();
    return () {
      _listeners.remove(listener);
      if (_listeners.isEmpty) {
        _linger?.cancel();
        _linger = Timer(linger, () {
          if (_listeners.isEmpty) _stop();
        });
      }
    };
  }

  void dispose() {
    _session.removeListener(_sessionChanged);
    _stop();
    _linger?.cancel();
    _state.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    switch (state) {
      case AppLifecycleState.resumed:
        _foreground = true;
        _wake();
      case AppLifecycleState.paused || AppLifecycleState.detached:
        _foreground = false;
        _stop();
      case AppLifecycleState.inactive || AppLifecycleState.hidden:
        // A call, the app switcher or a system sheet: keep it until the app is paused.
        break;
    }
  }

  bool get _wanted =>
      _listeners.isNotEmpty &&
      _foreground &&
      _session.status == SessionStatus.signedIn;

  void _sessionChanged() {
    if (_session.status == SessionStatus.signedIn) {
      _wake();
    } else {
      _stop();
    }
  }

  /// Connects when it should and is not connected: a new screen, a session, the app used again.
  void _wake() {
    final state = _state.value;
    if (_wanted && (state == LiveState.idle || state == LiveState.replaced)) {
      unawaited(_open());
    }
  }

  void _stop() {
    _generation += 1;
    _retry?.cancel();
    _failures = 0;
    _state.value = LiveState.idle;
    _drop(close: true);
  }

  void _drop({required bool close}) {
    final socket = _socket;
    _socket = null;
    unawaited(_subscription?.cancel());
    _subscription = null;
    if (close && socket != null) unawaited(socket.close(1000));
  }

  Future<void> _open() async {
    final run = ++_generation;
    _retry?.cancel();
    _state.value = LiveState.connecting;
    final LiveSocket socket;
    try {
      final ticket = await _ticket();
      if (run != _generation) return;
      socket = await _connect(_socketUri(ticket));
    } on Object {
      // A refused refresh or a suspension already changed the session, which stops this.
      if (run != _generation) return;
      _wanted ? _retryLater() : _stop();
      return;
    }
    if (run != _generation) {
      unawaited(socket.close(1000));
      return;
    }
    _socket = socket;
    _state.value = LiveState.open;
    _failures = 0;
    _subscription = socket.messages.listen(
      (message) {
        final frame = _parse(message);
        if (frame == null) return;
        for (final listener in [..._listeners]) {
          listener.frame?.call(frame);
        }
      },
      onDone: () {
        if (_socket != socket) return;
        _drop(close: false);
        _closed(socket.closeCode);
      },
      onError: (Object _) {
        // The stream ends next; onDone decides.
      },
    );
    for (final listener in [..._listeners]) {
      listener.resync?.call();
    }
  }

  /// `/ws?ticket=…` on the API's host; `wss:` when the API is on HTTPS. The ticket is never
  /// logged (SEC-80).
  Uri _socketUri(String ticket) => _baseUrl.replace(
    scheme: _baseUrl.scheme == 'https' ? 'wss' : 'ws',
    path: '/ws',
    queryParameters: {'ticket': ticket},
  );

  void _closed(int? code) {
    switch (code) {
      case 4001:
        _stop();
        unawaited(_session.expire());
      case 4003:
        _stop();
        unawaited(_session.markSuspended());
      case 4008:
        _state.value = LiveState.replaced;
      default:
        _retryLater();
    }
  }

  /// Waits a random 1–5 s, doubled for each failure in a row, at most 60 s, then connects.
  void _retryLater() {
    _state.value = LiveState.waiting;
    final (shortest, longest) = firstWait;
    final first =
        shortest.inMilliseconds +
        _random.nextDouble() *
            (longest.inMilliseconds - shortest.inMilliseconds);
    final wait = min(
      longestWait.inMilliseconds.toDouble(),
      first * pow(2, _failures),
    );
    _failures += 1;
    _retry = Timer(Duration(milliseconds: wait.round()), () {
      _wanted ? unawaited(_open()) : _stop();
    });
  }

  static LiveFrame? _parse(Object? message) {
    if (message is! String) return null;
    try {
      final value = jsonDecode(message);
      if (value is Map<String, Object?> && value['type'] is String) {
        return LiveFrame(value['type']! as String, value['data']);
      }
    } on FormatException {
      // Not JSON: not a frame.
    }
    return null;
  }
}

/// How often the phone pings. Without it a dead socket (Wi-Fi to mobile data, for example) is
/// never noticed: dart:io closes the socket when a pong does not come, and the retry and resync
/// take over. The server pings at the same rate (`services/api/src/ws.rs`).
const livePingEvery = Duration(seconds: 30);

Future<LiveSocket> _ioConnect(Uri uri) async {
  final socket = await WebSocket.connect(uri.toString());
  socket.pingInterval = livePingEvery;
  return _IoSocket(socket);
}

class _IoSocket implements LiveSocket {
  _IoSocket(this._socket);

  final WebSocket _socket;

  @override
  Stream<Object?> get messages => _socket;

  @override
  int? get closeCode => _socket.closeCode;

  @override
  Future<void> close(int code) => _socket.close(code);
}
