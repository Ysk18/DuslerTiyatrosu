import 'package:flutter/foundation.dart';

import 'token_store.dart';

enum SessionStatus { loading, signedOut, signedIn, suspended }

/// The app's login state.
class SessionController extends ChangeNotifier {
  SessionController(TokenStore store);

  SessionStatus get status => throw UnimplementedError();

  Future<void> restore() => throw UnimplementedError();
  Future<void> signIn(Tokens tokens) => throw UnimplementedError();
  Future<void> signOut() => throw UnimplementedError();
  Future<void> markSuspended() => throw UnimplementedError();
}
