import 'dart:async';
import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';

import '../../api/generated/auth/auth_client.dart';
import '../../api/generated/auth/models/google_sign_in_request.dart';
import '../../api/generated/auth/models/login_request.dart';
import '../../api/generated/auth/models/me.dart';
import '../../api/generated/auth/models/refresh_request.dart';
import '../../api/generated/auth/models/suspension_notice.dart';
import '../../api/generated/auth/models/suspension_proof_request.dart';
import '../api/api_error.dart';
import 'token_store.dart';

enum SessionStatus {
  /// The stored tokens are being read (launch screen).
  loading,

  /// No session: only the public screens (Welcome, log in, create account).
  signedOut,

  /// Tokens are stored; the API layer refreshes them as needed.
  signedIn,

  /// The API answered `403 account_suspended`; the tokens are gone (FR-02.10).
  suspended,
}

/// Why the last session ended. The router and the entry screens use it: an expired session or
/// "log out of all devices" returns to Log in, a logout or a deleted account to Welcome.
enum SessionEnd {
  /// The user logged out on this phone.
  loggedOut,

  /// The refresh token was rejected: the session ended elsewhere or ran out
  /// (M-AUTH-04.session-expired).
  expired,

  /// The user logged out of all devices (M-ACCOUNT-01.log-out-of-all-devices).
  loggedOutEverywhere,

  /// The user deleted their account (FR-01.19).
  deleted,
}

/// The app's login state. The router listens to it, so a change of [status] moves the user to
/// the matching screens.
///
/// Logging in and out goes through [AuthClient] over `createBaseDio` (no session, like the token
/// refresher): those calls carry no access token and never start a refresh. The account ([me])
/// is kept in memory only; its e-mail stays in the secure storage ([lastEmail]).
class SessionController extends ChangeNotifier {
  SessionController(this._store, {this._auth});

  final TokenStore _store;
  final AuthClient? _auth;
  SessionStatus _status = SessionStatus.loading;
  Me? _me;
  SessionEnd? _ended;
  SessionEnd? _endToTell;
  String? _lastEmail;
  String? _lastAccountId;
  bool _choosingUsername = false;

  /// What proves who the suspended user is, for the suspension notice (BG-ID-04): the refresh
  /// token the phone held, or the e-mail and password or Google ID token a refused sign-in
  /// carried. Memory only, used once by [suspensionNotice], gone when the session leaves the
  /// suspended state.
  SuspensionProofRequest? _suspensionProof;
  Future<SuspensionNotice?>? _notice;

  /// [endWith] runs, and whether the session expired meanwhile.
  bool _ending = false;
  bool _expiredWhileEnding = false;

  /// Counts session changes: [logIn], [signInWithGoogle], [signIn], [end] (log out, expiry,
  /// deletion), [signOut] and [markSuspended] each start a new one (SR-64). Work started for one
  /// session (a token refresh, the retry of a `401`, a queued change) compares it before acting,
  /// so it never stores tokens or sends a request for the next one.
  int _epoch = 0;

  SessionStatus get status => _status;

  /// The current session's number (see [_epoch]); a change means another session.
  int get epoch => _epoch;

  /// The token store, for the API layer.
  TokenStore get tokens => _store;

  /// The logged-in account, from the login answer or the last `GET /api/auth/me`; `null` until
  /// one of them arrived (after an app restart).
  Me? get me => _me;

  /// Why the last session ended; `null` while signed in or before any session.
  SessionEnd? get ended => _ended;

  /// The e-mail of the last account on this phone, to prefill Log in after its session ended.
  /// Kept in the secure storage until the user logs out or deletes the account.
  String? get lastEmail => _lastEmail;

  /// The account whose session ended last in this run of the app, to tell whether the same
  /// person logs in again (UI-171). `null` when it is not known.
  String? get lastAccountId => _lastAccountId;

  /// A first Google sign-in created the account: the router holds M-AUTH-06 until the user
  /// keeps or changes the generated username ([finishChoosingUsername]). Not stored: after a
  /// restart the user is simply in the app.
  bool get choosingUsername => _choosingUsername;

  AuthClient get _client =>
      _auth ?? (throw StateError('SessionController has no AuthClient'));

  /// Reads the stored tokens at app start. Unreadable storage counts as signed out. A phone
  /// whose account was suspended (no tokens, the marker) opens on M-AUTH-08 again until the
  /// user logs out there or logs in (UI-162).
  Future<void> restore() async {
    Tokens? tokens;
    var suspended = false;
    try {
      tokens = await _store.read();
      suspended = tokens == null && await _store.readSuspended();
    } on Object {
      await _store.clear();
    }
    try {
      _lastEmail = await _store.readEmail();
    } on Object {
      // Log in then starts with an empty field.
    }
    _set(
      tokens != null
          ? SessionStatus.signedIn
          : suspended
          ? SessionStatus.suspended
          : SessionStatus.signedOut,
    );
  }

  /// Forgets the suspended marker; a failing storage changes nothing for the user.
  Future<void> _forgetSuspended() async {
    try {
      await _store.writeSuspended(false);
    } on Object {
      // Best effort.
    }
  }

  /// Keeps [email] for the next Log in (`null` forgets it); a failing storage changes nothing
  /// for the user.
  Future<void> _rememberEmail(String? email) async {
    if (email == _lastEmail) return;
    _lastEmail = email;
    try {
      await _store.writeEmail(email);
    } on Object {
      // Best effort.
    }
  }

  /// The user id of the stored access token (`sub`), or `null` when it cannot be read.
  Future<String?> _storedAccountId() async {
    try {
      final token = (await _store.read())?.accessToken.split('.');
      if (token == null || token.length != 3) return null;
      final claims = jsonDecode(
        utf8.decode(base64Url.decode(base64Url.normalize(token[1]))),
      );
      return claims is Map ? claims['sub'] as String? : null;
    } on Object {
      return null;
    }
  }

  /// `POST /api/auth/login`. On success both tokens are stored and the user is signed in. A
  /// suspended account moves to the suspended screen. Failures are rethrown as the
  /// [DioException], so the screen can show them (`ApiError.from`).
  Future<Me> logIn({required String email, required String password}) async {
    try {
      final answer = await _client.login(
        body: LoginRequest(email: email, password: password),
      );
      final refresh = answer.refreshToken;
      // Without `X-Client: mobile` the API puts the refresh token in a cookie the app cannot use.
      if (refresh == null) {
        throw StateError('The login answer has no refresh token');
      }
      _epoch++;
      await _store.write(
        Tokens(accessToken: answer.accessToken, refreshToken: refresh),
      );
      await _forgetSuspended();
      _me = answer.user;
      await _rememberEmail(answer.user.email);
      _ended = null;
      _choosingUsername = false;
      _set(SessionStatus.signedIn, notify: true);
      return answer.user;
    } on DioException catch (error) {
      if (ApiError.from(error).code == 'account_suspended') {
        await markSuspended(
          proof: SuspensionProofRequest(email: email, password: password),
        );
      }
      rethrow;
    }
  }

  /// `POST /api/auth/google` with the ID token from Google. Like [logIn]: both tokens are stored
  /// and the user is signed in; a new account goes to M-AUTH-06 first. A suspended account moves
  /// to the suspended screen. Failures are rethrown as the [DioException].
  Future<Me> signInWithGoogle(String idToken) async {
    try {
      final answer = await _client.googleSignIn(
        body: GoogleSignInRequest(idToken: idToken),
      );
      final refresh = answer.refreshToken;
      if (refresh == null) {
        throw StateError('The Google sign-in answer has no refresh token');
      }
      _epoch++;
      await _store.write(
        Tokens(accessToken: answer.accessToken, refreshToken: refresh),
      );
      await _forgetSuspended();
      _me = answer.user;
      await _rememberEmail(answer.user.email);
      _ended = null;
      _choosingUsername = answer.created;
      _set(SessionStatus.signedIn, notify: true);
      return answer.user;
    } on DioException catch (error) {
      if (ApiError.from(error).code == 'account_suspended') {
        await markSuspended(
          proof: SuspensionProofRequest(googleIdToken: idToken),
        );
      }
      rethrow;
    }
  }

  /// The user kept or changed the generated username (M-AUTH-06): on to the app.
  void finishChoosingUsername() {
    if (!_choosingUsername) return;
    _choosingUsername = false;
    notifyListeners();
  }

  /// Logs out on this phone: forgets the tokens at once (the router moves to Welcome), then asks
  /// the API to end the session (`POST /api/auth/logout {refresh_token}`). If that call fails,
  /// the server session simply runs out.
  Future<void> logOut() async {
    Tokens? tokens;
    try {
      tokens = await _store.read();
    } on Object {
      tokens = null;
    }
    await end(SessionEnd.loggedOut);
    final auth = _auth;
    if (tokens == null || auth == null) return;
    try {
      await auth.logout(
        body: RefreshRequest(refreshToken: tokens.refreshToken),
      );
    } on Object {
      // Offline or a server error: the phone is logged out either way.
    }
  }

  /// Ends the session on this phone for [reason], after the API already ended it (log out of
  /// all devices, account deleted) or refused it (expired).
  Future<void> end(SessionEnd reason) async {
    _epoch++;
    _lastAccountId = _me?.id ?? await _storedAccountId();
    await _store.clear();
    await _forgetSuspended();
    if (reason == SessionEnd.loggedOut || reason == SessionEnd.deleted) {
      await _rememberEmail(null);
    }
    _me = null;
    _choosingUsername = false;
    _ended = _endToTell = reason;
    _set(SessionStatus.signedOut, notify: true);
  }

  /// Ends the session on purpose: [call] asks the API to end it (log out of all devices, delete
  /// the account), and when it succeeds the session ends for [reason]. The API announces the end
  /// as soon as it revoked the sessions (the live connection closes with 4001, parallel
  /// requests are refused), often before [call] returns: an expiry meanwhile is this ending, so
  /// Log in does not say "You've been logged out". If [call] fails, the session stays, unless it
  /// expired meanwhile; the error is rethrown.
  Future<void> endWith(SessionEnd reason, Future<void> Function() call) async {
    _ending = true;
    _expiredWhileEnding = false;
    try {
      await call();
    } on Object {
      _ending = false;
      if (_expiredWhileEnding) await expire();
      rethrow;
    }
    _ending = false;
    await end(reason);
  }

  /// The refresh token was rejected (M-AUTH-04.session-expired). While [endWith] runs, the
  /// expiry waits for its outcome; after the session ended, the reason given then stays.
  Future<void> expire() async {
    if (_ending) {
      _expiredWhileEnding = true;
      return;
    }
    if (_status == SessionStatus.signedOut) return;
    await end(SessionEnd.expired);
  }

  /// Stores tokens obtained elsewhere.
  Future<void> signIn(Tokens tokens) async {
    _epoch++;
    await _store.write(tokens);
    await _forgetSuspended();
    _ended = null;
    _choosingUsername = false;
    _set(SessionStatus.signedIn);
  }

  /// Leaves the suspended screen: there is no session left to end on the server.
  Future<void> signOut() async {
    _epoch++;
    await _store.clear();
    await _forgetSuspended();
    await _rememberEmail(null);
    _me = null;
    _choosingUsername = false;
    _set(SessionStatus.signedOut);
  }

  /// The account is suspended: the tokens go, and a marker keeps M-AUTH-08 after a restart.
  /// [proof] is what a refused sign-in carried (e-mail and password, Google ID token); without
  /// one, the refresh token stored until now proves the account for the suspension notice. A
  /// second call while suspended (parallel requests) keeps the first proof.
  Future<void> markSuspended({SuspensionProofRequest? proof}) async {
    _epoch++;
    proof ??= await _storedRefreshProof();
    if (proof != null) {
      _suspensionProof = proof;
      _notice = null;
    }
    await _store.clear();
    try {
      await _store.writeSuspended(true);
    } on Object {
      // Without the marker a restart shows Welcome; logging in shows M-AUTH-08 again.
    }
    _me = null;
    _choosingUsername = false;
    _ended = null;
    _set(SessionStatus.suspended);
  }

  Future<SuspensionProofRequest?> _storedRefreshProof() async {
    try {
      final tokens = await _store.read();
      return tokens == null
          ? null
          : SuspensionProofRequest(refreshToken: tokens.refreshToken);
    } on Object {
      return null;
    }
  }

  /// The reason and end of the suspension (`POST /api/auth/suspension`, BG-ID-04), asked once
  /// per suspension with the proof [markSuspended] kept, which is then forgotten. `null` when
  /// there is no proof (after a restart), the account is not suspended now (`404`), or the
  /// request fails: M-AUTH-08 then shows no reason.
  Future<SuspensionNotice?> suspensionNotice() => _notice ??= () async {
    final proof = _suspensionProof;
    _suspensionProof = null;
    final auth = _auth;
    if (proof == null || auth == null) return null;
    try {
      return await auth.suspensionNotice(body: proof);
    } on Object {
      return null;
    }
  }();

  /// Replaces the account after `GET /api/auth/me` or a change in the settings.
  void updateMe(Me me) {
    _me = me;
    unawaited(_rememberEmail(me.email));
    notifyListeners();
  }

  /// Why the last session ended, for the first Log in after it: that one says so and fills in the
  /// e-mail. `null` from then on ([ended] stays, for the router).
  SessionEnd? takeEndToTell() {
    final reason = _ended == null ? null : _endToTell;
    _endToTell = null;
    return reason;
  }

  /// Forgets why the last session ended, once a screen has said so.
  void clearEnded() => _ended = null;

  void _set(SessionStatus status, {bool notify = false}) {
    if (status != SessionStatus.suspended) {
      _suspensionProof = null;
      _notice = null;
    }
    if (status == _status && !notify) return;
    _status = status;
    notifyListeners();
  }
}
