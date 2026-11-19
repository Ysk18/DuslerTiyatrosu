import 'package:flutter/foundation.dart';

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

/// The app's login state. The router listens to it, so a change of [status] moves the user to
/// the matching screens.
class SessionController extends ChangeNotifier {
  SessionController(this._store);

  final TokenStore _store;
  SessionStatus _status = SessionStatus.loading;

  SessionStatus get status => _status;

  /// The token store, for the API layer.
  TokenStore get tokens => _store;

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

  Future<void> signIn(Tokens tokens) async {
    await _store.write(tokens);
    _set(SessionStatus.signedIn);
  }

  Future<void> signOut() async {
    await _store.clear();
    _set(SessionStatus.signedOut);
  }

  Future<void> markSuspended() async {
    await _store.clear();
    _set(SessionStatus.suspended);
  }

  void _set(SessionStatus status) {
    if (status == _status) return;
    _status = status;
    notifyListeners();
  }
}
