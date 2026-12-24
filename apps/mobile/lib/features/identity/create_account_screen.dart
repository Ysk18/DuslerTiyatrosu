import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import 'check_inbox_screen.dart';
import 'checks.dart';
import 'google.dart';
import 'parts.dart';

const _id = ScreenIds.createAccount;

/// M-AUTH-02 Create account (FR-01.1–FR-01.3, FR-01.6). Errors show when leaving a field or on
/// submit, never while typing (M-AUTH-02.errors); the button stays enabled. The server decides
/// the password strength (zxcvbn, score 3 or more) and answers its warning, shown under the
/// password. `202` always leads to M-AUTH-03, also for an e-mail that already has an account
/// (the e-mail itself explains it). Continue with Google comes first when this phone can; a new
/// Google account then picks its username (M-AUTH-06).
///
/// While typing, the server checks the username 400 ms after a pause ("Checking
/// availability…", then "Available" or why not; BG-ID-01, M-AUTH-02.username-checking) and
/// previews the password's strength 300 ms after one ("STRONG · 4/4"; BG-ID-02). Both only
/// inform: the button stays enabled and `register` decides. The "By creating an account you
/// agree to our Terms" line waits for a Terms page.
class CreateAccountScreen extends StatefulWidget {
  const CreateAccountScreen({super.key});

  @override
  State<CreateAccountScreen> createState() => _CreateAccountScreenState();
}

class _CreateAccountScreenState extends State<CreateAccountScreen>
    with GoogleSignInFlow<CreateAccountScreen> {
  final _email = TextEditingController();
  final _username = TextEditingController();
  final _password = TextEditingController();
  final _emailFocus = FocusNode();
  final _usernameFocus = FocusNode();
  final _passwordFocus = FocusNode();
  String? _emailError;
  String? _usernameError;
  String? _passwordError;
  DateTime? _retryAt;
  bool _busy = false;
  bool _offline = false;

  /// A server answer that belongs to no field (UI-130).
  String? _formError;

  late final _usernameCheck = UsernameChecker(
    (name) => AppScope.of(context).api.users.usernameAvailable(username: name),
  );
  late final _strength = PasswordStrengthPreview(
    (body) => AppScope.of(context).api.auth.passwordStrength(body: body),
  );

  void _checksChanged() => setState(() {});

  void _previewStrength() => _strength.update(
    _password.text,
    email: _email.text,
    username: _username.text,
  );

  @override
  void initState() {
    super.initState();
    _usernameCheck.addListener(_checksChanged);
    _strength.addListener(_checksChanged);
    // Check a field when the user leaves it.
    _emailFocus.addListener(() {
      if (!_emailFocus.hasFocus && _email.text.isNotEmpty) {
        setState(() => _emailError = emailError(_email.text));
      }
    });
    _usernameFocus.addListener(() {
      if (!_usernameFocus.hasFocus && _username.text.isNotEmpty) {
        setState(() => _usernameError = usernameError(_username.text));
      }
    });
    _passwordFocus.addListener(() {
      if (!_passwordFocus.hasFocus && _password.text.isNotEmpty) {
        setState(() => _passwordError = newPasswordError(_password.text));
      }
    });
  }

  @override
  void dispose() {
    _usernameCheck.dispose();
    _strength.dispose();
    for (final controller in [_email, _username, _password]) {
      controller.dispose();
    }
    for (final node in [_emailFocus, _usernameFocus, _passwordFocus]) {
      node.dispose();
    }
    super.dispose();
  }

  Future<void> _submit() async {
    if (_busy) return;
    final email = _email.text.trim();
    setState(() {
      _emailError = emailError(email);
      _usernameError = usernameError(_username.text);
      _passwordError = newPasswordError(_password.text);
      _offline = false;
      _formError = null;
      googleProblem = null;
    });
    // Tapping the button moves focus to the first error (design D1).
    final firstError = [
      (_emailError, _emailFocus),
      (_usernameError, _usernameFocus),
      (_passwordError, _passwordFocus),
    ].where((field) => field.$1 != null).firstOrNull;
    if (firstError != null) {
      firstError.$2.requestFocus();
      return;
    }

    setState(() => _busy = true);
    try {
      await AppScope.of(context).api.auth.register(
        body: RegisterRequest(
          email: email,
          username: _username.text,
          password: _password.text,
        ),
      );
      if (!mounted) return;
      setState(() => _busy = false);
      await context.push(Paths.checkInbox, extra: CheckInbox(email: email));
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        switch (failure) {
          case ApiError(isNetwork: true):
            _offline = true;
          case ApiError(status: 409):
            _usernameError = 'That username is taken.';
          case ApiError(code: 'rate_limited'):
            _retryAt = retryAt(failure.retryAfter);
          case ApiError(code: 'validation'):
            _showValidation(failure.message);
          default:
            _formError = sentence(failure.message);
        }
      });
    }
  }

  /// Puts a `422` message under the field it is about (identity `domain.rs` wording).
  void _showValidation(String message) {
    final lower = message.toLowerCase();
    if (lower.contains('e-mail')) {
      _emailError = 'Enter an e-mail like name@example.com';
    } else if (lower.contains('lowercase letters')) {
      _usernameError = 'Use 3–30 lowercase letters, numbers or _.';
    } else if (lower.contains('username')) {
      _usernameError = sentence(message);
    } else {
      _passwordError = sentence(message);
    }
  }

  @override
  Widget build(BuildContext context) {
    final problem = googleProblem;
    final locked = _busy || googleBusy;
    final check = _usernameCheck.check;
    final shownUsernameError =
        _usernameError ??
        (check.state == UsernameState.unavailable ? check.message : null);
    final username = shownUsernameError == null
        ? usernameStatus(context, check, _id)
        : (notes: const <FieldNote>[], trailing: null);
    final meter = strengthStatus(
      _strength.strength,
      _id,
      lengthOk: newPasswordError(_password.text) == null,
    );
    final passwordNotes = _passwordError == null
        ? meter.notes
        : const <FieldNote>[];
    return AuthForm(
      id: _id,
      eyebrow: 'OPEN YOUR CINEMA',
      title: 'Create account',
      onBack: () =>
          context.canPop() ? context.pop() : context.go(Paths.welcome),
      dock: [
        Button.primary(
          id: '$_id.create-account',
          label: 'Create account',
          loading: _busy,
          loadingLabel: 'Creating account',
          rateLimitedUntil: _retryAt,
          expand: true,
          onPressed: googleBusy ? null : _submit,
        ),
        LinkLine(
          id: '$_id.log-in',
          lead: 'Already have an account?',
          label: 'Log in',
          // Pushed, so Back (on screen and the system's) returns here (UI-181).
          onPressed: locked ? null : () => unawaited(context.push(Paths.logIn)),
        ),
      ],
      children: [
        if (_offline) const NetworkErrorNotice(screenId: _id),
        if (_formError != null)
          FormErrorNotice(screenId: _id, message: _formError!),
        if (problem != null)
          GoogleProblemNotice(
            screenId: _id,
            problem: problem,
            wait: googleWait,
          ),
        // The keyboard needs the room: the fields stay in view (M-AUTH-02.errors).
        if ((AppScope.maybeOf(context)?.google.available ?? false) &&
            (googleBusy || !keyboardOpen(context))) ...[
          GoogleButton(
            id: '$_id.google',
            busy: googleBusy,
            onPressed: _busy ? null : () => continueWithGoogle(_id),
          ),
          const OrWithEmail(),
        ],
        AutofillGroup(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              FieldGap(
                child: SolarisTextField(
                  id: '$_id.email',
                  // A fixed field loses its error as it is edited (UI-058).
                  onChanged: (_) {
                    if (_emailError != null) {
                      setState(() => _emailError = null);
                    }
                    if (_password.text.isNotEmpty) _previewStrength();
                  },
                  controller: _email,
                  focusNode: _emailFocus,
                  label: 'E-mail',
                  errorText: _emailError,
                  readOnly: locked,
                  keyboardType: TextInputType.emailAddress,
                  textInputAction: TextInputAction.next,
                  autofillHints: locked ? null : const [AutofillHints.email],
                ),
              ),
              FieldGap(
                child: SolarisTextField(
                  id: '$_id.username',
                  // A fixed field loses its error as it is edited (UI-058).
                  onChanged: (value) {
                    if (_usernameError != null) {
                      setState(() => _usernameError = null);
                    }
                    _usernameCheck.update(
                      value,
                      skip: usernameError(value) != null,
                    );
                    if (_password.text.isNotEmpty) _previewStrength();
                  },
                  controller: _username,
                  focusNode: _usernameFocus,
                  label: 'Username',
                  prefixText: '@',
                  helperText: 'Lowercase a–z, 0–9 and _',
                  errorText: shownUsernameError,
                  notes: username.notes,
                  trailing: username.trailing,
                  readOnly: locked,
                  textInputAction: TextInputAction.next,
                  autofillHints: locked
                      ? null
                      : const [AutofillHints.newUsername],
                  inputFormatters: [lowercase],
                ),
              ),
              FieldGap(
                child: SolarisTextField(
                  id: '$_id.password',
                  // A fixed field loses its error as it is edited (UI-058).
                  onChanged: (_) {
                    if (_passwordError != null) {
                      setState(() => _passwordError = null);
                    }
                    _previewStrength();
                  },
                  kind: TextFieldKind.password,
                  controller: _password,
                  focusNode: _passwordFocus,
                  label: 'Password',
                  helperText: passwordNotes.isEmpty
                      ? 'At least 10 characters.'
                      : null,
                  errorText: _passwordError,
                  strength: meter.score,
                  strengthLabel: meter.label,
                  notes: passwordNotes,
                  readOnly: locked,
                  textInputAction: TextInputAction.done,
                  autofillHints: locked
                      ? null
                      : const [AutofillHints.newPassword],
                  onSubmitted: (_) => unawaited(_submit()),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}
