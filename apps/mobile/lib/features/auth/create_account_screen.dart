import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/auth/models/register_request.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import 'auth_parts.dart';
import 'check_inbox_screen.dart';
import 'google_parts.dart';

const _id = ScreenIds.createAccount;

/// M-AUTH-02 Create account (FR-01.1–FR-01.3, FR-01.6). Errors show when leaving a field or on
/// submit, never while typing (M-AUTH-02.errors); the button stays enabled. The server decides
/// the password strength (zxcvbn, score 3 or more) and answers its warning, shown under the
/// password. `202` always leads to M-AUTH-03, also for an e-mail that already has an account
/// (the e-mail itself explains it). There is no live username check: the API has no route for
/// it, so a taken name is reported on submit (`409`). Continue with Google comes first when this
/// phone can; a new Google account then picks its username (M-AUTH-06).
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
  final _wait = Countdown();
  String? _emailError;
  String? _usernameError;
  String? _passwordError;
  bool _busy = false;
  bool _offline = false;

  @override
  void initState() {
    super.initState();
    _wait.addListener(() => setState(() {}));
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
    for (final controller in [_email, _username, _password]) {
      controller.dispose();
    }
    for (final node in [_emailFocus, _usernameFocus, _passwordFocus]) {
      node.dispose();
    }
    _wait.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    if (_busy || _wait.running) return;
    final email = _email.text.trim();
    setState(() {
      _emailError = emailError(email);
      _usernameError = usernameError(_username.text);
      _passwordError = newPasswordError(_password.text);
      _offline = false;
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
      await context.push(Routes.checkInbox, extra: CheckInbox(email: email));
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
            _wait.start(failure.retryAfter ?? const Duration(seconds: 60));
          case ApiError(code: 'validation'):
            _showValidation(failure.message);
          default:
            _passwordError = sentence(failure.message);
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
    final waiting = _wait.running;
    final problem = googleProblem;
    return AuthForm(
      id: _id,
      eyebrow: 'OPEN YOUR CINEMA',
      title: 'Create account',
      onBack: () =>
          context.canPop() ? context.pop() : context.go(Routes.welcome),
      dock: [
        SubmitButton(
          id: '$_id.create-account',
          label: waiting
              ? 'Try again in ${formatWait(_wait.remaining)}'
              : 'Create account',
          busy: _busy,
          icon: waiting ? Icons.timer_outlined : null,
          onPressed: waiting ? null : _submit,
        ),
        AuthLink(
          id: '$_id.log-in',
          lead: 'Already have an account?',
          label: 'Log in',
          onPressed: _busy ? null : () => context.go(Routes.logIn),
        ),
      ],
      children: [
        if (_offline) const NetworkErrorBanner(screenId: _id),
        if (problem != null)
          GoogleProblemBanner(screenId: _id, problem: problem),
        if (AppScope.maybeOf(context)?.google.available ?? false) ...[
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
              AuthField(
                id: '$_id.email',
                controller: _email,
                focusNode: _emailFocus,
                label: 'E-mail',
                error: _emailError,
                readOnly: _busy,
                keyboardType: TextInputType.emailAddress,
                autofillHints: const [AutofillHints.email],
                autocorrect: false,
              ),
              AuthField(
                id: '$_id.username',
                controller: _username,
                focusNode: _usernameFocus,
                label: 'Username',
                prefix: '@',
                helper: 'Lowercase a–z, 0–9 and _',
                error: _usernameError,
                readOnly: _busy,
                autofillHints: const [AutofillHints.newUsername],
                autocorrect: false,
                inputFormatters: [lowercase],
              ),
              PasswordField(
                id: '$_id.password',
                showId: '$_id.show-password',
                controller: _password,
                focusNode: _passwordFocus,
                helper: 'At least 10 characters.',
                error: _passwordError,
                readOnly: _busy,
                autofillHints: const [AutofillHints.newPassword],
                onSubmitted: (_) => _submit(),
              ),
            ],
          ),
        ),
      ],
    );
  }
}
