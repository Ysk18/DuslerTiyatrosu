import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

import '../core/live/live_connection.dart';
import '../design/banner.dart';
import 'app_scope.dart';

/// What the offline banner shows (UI-178).
enum ConnectionStatus {
  /// Everything reaches the server; no banner.
  online,

  /// The live connection dropped and is trying again: "Reconnecting…".
  reconnecting,

  /// A request could not reach the server: "You're offline. Some things may not load."
  offline,

  /// Just came back: "Back online" for a moment, then [online].
  backOnline,
}

/// Whether the app reaches the server, from two sources: the live connection (`/ws`) and the
/// HTTP requests ([interceptor], added to the app's Dio). A request that cannot connect marks the
/// app offline, and so does one that got no answer in time unless the live connection is open
/// (one slow request is not a lost connection); any answer from the server (even an error) or the live connection
/// opening marks it online again.
///
/// On every return to online it calls the [addReconnectListener] listeners, so screens reload
/// what they show ([OnReconnect]); the live connection's own resync covers its listeners.
class ConnectionMonitor extends ChangeNotifier
    implements ValueListenable<ConnectionStatus> {
  ConnectionMonitor({
    this.live,
    this.backOnlineFor = const Duration(seconds: 3),
  }) {
    live?.addListener(_liveChanged);
  }

  /// The live connection's state (`LiveConnection.state`).
  final ValueListenable<LiveState>? live;

  /// How long "Back online" stays.
  final Duration backOnlineFor;

  bool _networkDown = false;
  bool _liveDown = false;
  bool _wasDown = false;
  Timer? _backOnline;
  ConnectionStatus _status = ConnectionStatus.online;
  final _reconnect = <VoidCallback>[];

  @override
  ConnectionStatus get value => _status;

  /// The app reaches the server (no banner, or "Back online").
  bool get isOnline =>
      _status == ConnectionStatus.online ||
      _status == ConnectionStatus.backOnline;

  /// Calls [listener] each time the app is back online; returns the function that stops it.
  VoidCallback addReconnectListener(VoidCallback listener) {
    _reconnect.add(listener);
    return () => _reconnect.remove(listener);
  }

  /// The Dio interceptor that reports what each request found.
  late final Interceptor interceptor = InterceptorsWrapper(
    onResponse: (response, handler) {
      reportOnline();
      handler.next(response);
    },
    onError: (error, handler) {
      if (error.response != null) {
        reportOnline();
      } else if (_unreachable(error.type) ||
          (_tooSlow(error.type) && live?.value != LiveState.open)) {
        reportOffline();
      }
      handler.next(error);
    },
  );

  static bool _unreachable(DioExceptionType type) => switch (type) {
    DioExceptionType.connectionError ||
    DioExceptionType.connectionTimeout => true,
    _ => false,
  };

  static bool _tooSlow(DioExceptionType type) =>
      type == DioExceptionType.sendTimeout ||
      type == DioExceptionType.receiveTimeout;

  /// A request could not reach the server.
  void reportOffline() {
    _networkDown = true;
    _update();
  }

  /// The server answered.
  void reportOnline() {
    if (!_networkDown) return;
    _networkDown = false;
    _update();
  }

  void _liveChanged() {
    switch (live!.value) {
      case LiveState.open:
        _liveDown = false;
        // The socket opened, so the network is back too.
        _networkDown = false;
      case LiveState.waiting:
        _liveDown = true;
      case LiveState.connecting:
        // Still down while it retries; a first connect is not a drop.
        break;
      case LiveState.idle || LiveState.replaced:
        // Stopped on purpose (signed out, in the background, another device): no news.
        _liveDown = false;
    }
    _update();
  }

  void _update() {
    final ConnectionStatus next;
    if (_networkDown) {
      next = ConnectionStatus.offline;
    } else if (_liveDown) {
      next = ConnectionStatus.reconnecting;
    } else if (_wasDown) {
      next = ConnectionStatus.backOnline;
    } else {
      next = _status == ConnectionStatus.backOnline
          ? ConnectionStatus.backOnline
          : ConnectionStatus.online;
    }
    final down = _networkDown || _liveDown;
    if (_wasDown && !down) {
      _wasDown = false;
      _backOnline?.cancel();
      _backOnline = Timer(backOnlineFor, () {
        _set(ConnectionStatus.online);
      });
      for (final listener in [..._reconnect]) {
        listener();
      }
    }
    if (down) {
      _wasDown = true;
      _backOnline?.cancel();
    }
    _set(next);
  }

  void _set(ConnectionStatus next) {
    if (next == _status) return;
    _status = next;
    notifyListeners();
  }

  @override
  void dispose() {
    live?.removeListener(_liveChanged);
    _backOnline?.cancel();
    super.dispose();
  }
}

/// Reloads a screen when the app is back online after being offline (UI-178): mix it into the
/// screen's `State` and override [onReconnect]. Screens with live updates also get
/// `LiveUpdates.onLiveResync` when the socket reopens; both may run, so keep loads idempotent.
mixin OnReconnect<T extends StatefulWidget> on State<T> {
  VoidCallback? _stop;

  /// The app is back online: load again what failed or may be stale.
  void onReconnect();

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _stop ??= AppScope.maybeOf(context)?.connection?.addReconnectListener(() {
      if (mounted) onReconnect();
    });
  }

  @override
  void dispose() {
    _stop?.call();
    super.dispose();
  }
}

/// The connection banner (C-BANNER) under the app bar: offline, reconnecting, back online.
/// Nothing while online, or without a [ConnectionMonitor] in the [AppScope]. `SolarisScaffold`
/// puts it on every screen; [offlineText] lets a screen say more ("New messages will load when
/// you're back.").
class ConnectionBanner extends StatelessWidget {
  const ConnectionBanner({super.key, this.offlineText, this.backOnlineText});

  final String? offlineText;

  /// What came back, when the screen knows ("Back online · 3 new", W-CHAT-07.back-online).
  final String? backOnlineText;

  @override
  Widget build(BuildContext context) {
    final monitor = AppScope.maybeOf(context)?.connection;
    if (monitor == null) return const SizedBox.shrink();
    return ValueListenableBuilder<ConnectionStatus>(
      valueListenable: monitor,
      builder: (context, status, _) => switch (status) {
        ConnectionStatus.online => const SizedBox.shrink(),
        ConnectionStatus.offline => SolarisBanner(
          id: 'C-BANNER.offline',
          kind: BannerKind.offline,
          text: offlineText ?? "You're offline. Some things may not load.",
        ),
        ConnectionStatus.reconnecting => const SolarisBanner(
          id: 'C-BANNER.reconnecting',
          kind: BannerKind.reconnecting,
          text: 'Reconnecting…',
        ),
        ConnectionStatus.backOnline => SolarisBanner(
          id: 'C-BANNER.back-online',
          kind: BannerKind.backOnline,
          text: backOnlineText ?? 'Back online',
        ),
      },
    );
  }
}
