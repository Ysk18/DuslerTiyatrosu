import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';

import '../../api/generated/auth/auth_client.dart';
import '../../api/generated/auth/models/google_sign_in_request.dart';
import '../../api/generated/auth/models/login_request.dart';
import '../../api/generated/auth/models/me.dart';
import '../../api/generated/auth/models/refresh_request.dart';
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
/// is kept in memory only.
class SessionController extends ChangeNotifier {
  SessionController(this._store, {this._auth});

  final TokenStore _store;
  final AuthClient? _auth;
  SessionStatus _status = SessionStatus.loading;
  Me? _me;
  SessionEnd? _ended;
  String? _lastEmail;
  bool _choosingUsername = false;

  SessionStatus get status => _status;

  /// The token store, for the API layer.
  TokenStore get tokens => _store;

  /// The logged-in account, from the login answer or the last `GET /api/auth/me`; `null` until
  /// one of them arrived (after an app restart).
  Me? get me => _me;

  /// Why the last session ended; `null` while signed in or before any session.
  SessionEnd? get ended => _ended;

  /// The e-mail of the last login in this run of the app, to prefill Log in after a session
  /// ended. Never stored.
  String? get lastEmail => _lastEmail;

  /// A first Google sign-in created the account: the router holds M-AUTH-06 until the user
  /// keeps or changes the generated username ([finishChoosingUsername]). Not stored: after a
  /// restart the user is simply in the app.
  bool get choosingUsername => _choosingUsername;

  AuthClient get _client =>
      _auth ?? (throw StateError('SessionController has no AuthClient'));

  /// Reads the stored tokens at app start. Unreadable storage counts as signed out.
  Future<void> restore() async {
    Tokens? tokens;
    try {
      tokens = await _store.read();
    } on Object {
      await _store.clear();
    }
    _set(tokens == null ? SessionStatus.signedOut : SessionStatus.signedIn);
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
      await _store.write(
        Tokens(accessToken: answer.accessToken, refreshToken: refresh),
      );
      _me = answer.user;
      _lastEmail = answer.user.email;
      _ended = null;
      _choosingUsername = false;
      _set(SessionStatus.signedIn, notify: true);
      return answer.user;
    } on DioException catch (error) {
      if (ApiError.from(error).code == 'account_suspended') {
        await markSuspended();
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
      await _store.write(
        Tokens(accessToken: answer.accessToken, refreshToken: refresh),
      );
      _me = answer.user;
      _lastEmail = answer.user.email;
      _ended = null;
      _choosingUsername = answer.created;
      _set(SessionStatus.signedIn, notify: true);
      return answer.user;
    } on DioException catch (error) {
      if (ApiError.from(error).code == 'account_suspended') {
        await markSuspended();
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
    await _store.clear();
    _me = null;
    _choosingUsername = false;
    _ended = reason;
    _set(SessionStatus.signedOut, notify: true);
  }

  /// The refresh token was rejected (M-AUTH-04.session-expired).
  Future<void> expire() => end(SessionEnd.expired);

  /// Stores tokens obtained elsewhere.
  Future<void> signIn(Tokens tokens) async {
    await _store.write(tokens);
    _ended = null;
    _choosingUsername = false;
    _set(SessionStatus.signedIn);
  }

  /// Leaves the suspended screen: there is no session left to end on the server.
  Future<void> signOut() async {
    await _store.clear();
    _me = null;
    _choosingUsername = false;
    _set(SessionStatus.signedOut);
  }

  Future<void> markSuspended() async {
    await _store.clear();
    _me = null;
    _choosingUsername = false;
    _ended = null;
    _set(SessionStatus.suspended);
  }

  /// Replaces the account after `GET /api/auth/me` or a change in the settings.
  void updateMe(Me me) {
    _me = me;
    notifyListeners();
  }

  /// Forgets why the last session ended, once a screen has said so.
  void clearEnded() => _ended = null;

  void _set(SessionStatus status, {bool notify = false}) {
    if (status == _status && !notify) return;
    _status = status;
    notifyListeners();
  }
}
