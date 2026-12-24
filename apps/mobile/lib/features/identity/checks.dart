import 'dart:async';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';

// The server's checks while a form is typed (BG-ID-01 username availability, BG-ID-02 password
// strength), shared by M-AUTH-02, M-ACCOUNT-02 and M-ACCOUNT-03 like the web's `checks.ts`. The
// server still decides when the form is sent: a check that cannot answer shows nothing, and the
// buttons stay enabled whatever a check says.

/// Where a username check is.
enum UsernameState {
  /// Nothing to ask (empty, the client's own rule already failed, the current name), or the
  /// check could not answer.
  idle,

  /// Typed, waiting for the pause and the answer: "Checking availability…".
  checking,

  /// "Available".
  available,

  /// Taken, reserved or not a username: [UsernameCheck.message] goes under the field.
  unavailable,
}

/// What the server says about a username while it is typed (BG-ID-01).
@immutable
class UsernameCheck {
  const UsernameCheck(this.state, [this.message]);

  static const idle = UsernameCheck(UsernameState.idle);

  final UsernameState state;

  /// Why it cannot be taken (copy.md wording); only for [UsernameState.unavailable].
  final String? message;

  static UsernameCheck of(UsernameAvailability answer) {
    if (answer.available) return const UsernameCheck(UsernameState.available);
    return switch (answer.reason) {
      UsernameProblem.taken => const UsernameCheck(
        UsernameState.unavailable,
        'That username is taken.',
      ),
      UsernameProblem.invalidFormat => const UsernameCheck(
        UsernameState.unavailable,
        'Use 3–30 lowercase letters, numbers or _.',
      ),
      UsernameProblem.reserved => const UsernameCheck(
        UsernameState.unavailable,
        'That username is not available.',
      ),
      _ => idle,
    };
  }
}

/// Asks `GET /api/users/username-available` 400 ms after typing stops ([update]); [check] is
/// `checking` from the first key until the answer for the latest name.
class UsernameChecker extends ChangeNotifier {
  UsernameChecker(this._ask);

  final Future<UsernameAvailability> Function(String username) _ask;
  Timer? _timer;
  int _asked = 0;
  bool _disposed = false;
  UsernameCheck _check = UsernameCheck.idle;

  UsernameCheck get check => _check;

  /// [name] was typed. [skip]: nothing to ask (empty, the client's rule failed, the current
  /// name).
  void update(String name, {bool skip = false}) {
    _timer?.cancel();
    final asked = ++_asked;
    if (skip || name.isEmpty) {
      _set(UsernameCheck.idle);
      return;
    }
    _set(const UsernameCheck(UsernameState.checking));
    _timer = Timer(const Duration(milliseconds: 400), () async {
      UsernameCheck next;
      try {
        next = UsernameCheck.of(await _ask(name));
      } on Object {
        next = UsernameCheck.idle;
      }
      if (asked == _asked) _set(next);
    });
  }

  void _set(UsernameCheck check) {
    if (_disposed) return;
    _check = check;
    notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _timer?.cancel();
    super.dispose();
  }
}

/// The username field's status line and the mark at its end (M-AUTH-02, M-ACCOUNT-02):
/// "Checking availability…" with a spinner, then "Available" with a tick. Nothing while the
/// field shows an error.
({List<FieldNote> notes, Widget? trailing}) usernameStatus(
  BuildContext context,
  UsernameCheck check,
  String screenId,
) {
  final colors = context.colors;
  return switch (check.state) {
    UsernameState.checking => (
      notes: [
        FieldNote(
          FieldNoteTone.pending,
          'Checking availability…',
          id: '$screenId.username-checking',
        ),
      ],
      trailing: SizedBox.square(
        dimension: 18,
        child: CircularProgressIndicator(
          strokeWidth: 2,
          color: colors.textSecondary,
        ),
      ),
    ),
    UsernameState.available => (
      notes: [
        FieldNote(
          FieldNoteTone.ok,
          'Available',
          id: '$screenId.username-available',
        ),
      ],
      trailing: Icon(
        Symbols.check_circle_rounded,
        size: 22,
        color: colors.successText,
      ),
    ),
    _ => (notes: const <FieldNote>[], trailing: null),
  };
}

/// Asks `POST /api/auth/password-strength` 300 ms after typing stops ([update]), with the e-mail
/// and username as hints. [strength] is `null` while there is nothing to show: an empty password,
/// no answer yet for this password, a failed request, or an answer without a verdict (not `ok`
/// and no reason: the contract's placeholder hides the meter).
class PasswordStrengthPreview extends ChangeNotifier {
  PasswordStrengthPreview(this._ask);

  final Future<PasswordStrength> Function(PasswordStrengthRequest body) _ask;
  Timer? _timer;
  int _asked = 0;
  bool _disposed = false;
  PasswordStrength? _strength;

  PasswordStrength? get strength => _strength;

  void update(String password, {String? email, String? username}) {
    _timer?.cancel();
    final asked = ++_asked;
    _set(null);
    if (password.isEmpty) return;
    final body = PasswordStrengthRequest(
      password: password,
      email: _hint(email),
      username: _hint(username),
    );
    _timer = Timer(const Duration(milliseconds: 300), () async {
      PasswordStrength? next;
      try {
        final answer = await _ask(body);
        next = answer.ok || answer.reason != null ? answer : null;
      } on Object {
        next = null;
      }
      if (asked == _asked) _set(next);
    });
  }

  static String? _hint(String? value) {
    final trimmed = value?.trim();
    return trimmed == null || trimmed.isEmpty ? null : trimmed;
  }

  void _set(PasswordStrength? strength) {
    if (_disposed || strength == _strength) return;
    _strength = strength;
    notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _timer?.cancel();
    super.dispose();
  }
}

const _strengthWords = ['Too weak', 'Too weak', 'Fair', 'Good', 'Strong'];

/// The meter and its lines under a new password (M-AUTH-02, M-ACCOUNT-03): "STRONG · 4/4" and
/// "Strong password", or the estimator's reason and "Needs to be Good (3 of 4) or stronger".
/// [lengthOk] false: the field's own "At least 10 characters." already says what is wrong, so no
/// second line. `score` is `null` when there is no meter.
({int? score, String? label, List<FieldNote> notes}) strengthStatus(
  PasswordStrength? strength,
  String screenId, {
  required bool lengthOk,
}) {
  if (strength == null) return (score: null, label: null, notes: const []);
  final score = strength.score.clamp(0, 4);
  final label = _strengthWords[score];
  if (strength.ok) {
    return (
      score: score,
      label: label,
      notes: [
        FieldNote(
          FieldNoteTone.ok,
          score >= 4 ? 'Strong password' : 'Good password',
          id: '$screenId.password-ok',
        ),
      ],
    );
  }
  if (!lengthOk) return (score: score, label: label, notes: const []);
  final reason = strength.reason;
  return (
    score: score,
    label: label,
    notes: [
      if (reason != null)
        FieldNote(
          FieldNoteTone.warn,
          sentence(reason),
          id: '$screenId.password-reason',
        ),
      const FieldNote(
        FieldNoteTone.error,
        'Needs to be Good (3 of 4) or stronger',
      ),
    ],
  );
}
