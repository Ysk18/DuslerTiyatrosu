import 'dart:async';
import 'dart:collection';

import 'package:solaris/core/session/google_auth.dart';

/// A fake Google sign-in: each [idToken] call takes the next answer, an ID token (`String`), a
/// [GoogleFailure], a [Completer] the test completes later (the loading state) or any other
/// [Exception], thrown as the plugin would (an unexpected failure). The last answer repeats.
class FakeGoogle implements GoogleAuth {
  FakeGoogle([List<Object> answers = const ['google-id-token']])
    : _answers = Queue.of(answers);

  final Queue<Object> _answers;
  int calls = 0;

  @override
  bool get available => true;

  @override
  Future<String> idToken() async {
    calls++;
    final answer = _answers.length > 1
        ? _answers.removeFirst()
        : _answers.first;
    return switch (answer) {
      final String token => token,
      final GoogleFailure failure => throw GoogleSignInFailed(failure),
      final Completer<String> pending => pending.future,
      final Exception unexpected => throw unexpected,
      _ => throw ArgumentError('unknown answer $answer'),
    };
  }
}
