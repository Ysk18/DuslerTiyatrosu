import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/auth/models/resend_request.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/session_controller.dart';
import '../../core/test_id.dart';
import 'auth_parts.dart';
import 'check_inbox_screen.dart';

const _id = ScreenIds.logIn;

/// One message for an unknown e-mail and a wrong password (M-AUTH-04.wrong-e-mail-or-password).
const _wrongCredentials = 'E-mail or password is incorrect.';

/// The wait when a `429` comes without `Retry-After` (it always has one; this is a fallback).
const _defaultWait = Duration(seconds: 60);

enum _Banner { none, notVerified, tooMany, network, sessionExpired }

/// M-AUTH-04: log in with e-mail and password (FR-01.7, FR-01.17, FR-01.18). States:
/// `.wrong-e-mail-or-password` (one message for an unknown e-mail and a wrong password),
/// `.e-mail-not-verified` (resend), `.too-many-attempts` (countdown from `Retry-After`),
/// `.logging-in`, `.network-error`, `.session-expired` (after a rejected refresh, with the
/// e-mail prefilled). Success needs no navigation: the router moves a signed-in user to Home.
class LogInScreen extends StatefulWidget {
  const LogInScreen({super.key, required this.session});

  final SessionController session;

  @override
  State<LogInScreen> createState() => _LogInScreenState();
}

class _LogInScreenState extends State<LogInScreen> {
  // Prefilled only when the session ended without the user's choice (expired, or logged out of
  // all devices), never after logging out or deleting the account.
  late final _email = TextEditingController(
    text: switch (widget.session.ended) {
      SessionEnd.expired ||
      SessionEnd.loggedOutEverywhere => widget.session.lastEmail ?? '',
      _ => '',
    },
  );
  final _password = TextEditingController();
  final _passwordFocus = FocusNode();
  final _wait = Countdown();
  late final bool _expired = widget.session.ended == SessionEnd.expired;
  late _Banner _banner = _expired ? _Banner.sessionExpired : _Banner.none;
  bool _busy = false;
  bool _resending = false;
  String? _emailError;
  String? _passwordError;
  String _sentTo = '';

  @override
  void initState() {
    super.initState();
    _wait.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _email.dispose();
    _password.dispose();
    _passwordFocus.dispose();
    _wait.dispose();
    super.dispose();
  }

  Future<void> _logIn() async {
    if (_busy || _wait.running) return;
    final email = _email.text.trim();
    final problem = emailError(email);
    setState(() {
      _emailError = problem;
      _passwordError = null;
    });
    if (problem != null) return;
    if (_password.text.isEmpty) {
      _passwordFocus.requestFocus();
      return;
    }
    setState(() => _busy = true);
    try {
      await widget.session.logIn(email: email, password: _password.text);
      TextInput.finishAutofillContext();
      // The router moves the user to Home; this screen is gone.
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        _banner = _Banner.none;
        switch (failure) {
          case ApiError(isNetwork: true):
            _banner = _Banner.network;
          case ApiError(status: 401):
            _passwordError = _wrongCredentials;
          case ApiError(code: 'email_not_verified'):
            _banner = _Banner.notVerified;
            _sentTo = email;
          case ApiError(code: 'rate_limited'):
            _banner = _Banner.tooMany;
            _wait.start(failure.retryAfter ?? _defaultWait);
          case ApiError(code: 'account_suspended'):
            break; // The session shows M-AUTH-08.
          default:
            _passwordError = sentence(failure.message);
        }
      });
    } on Object {
      // Not an API answer: a login answer without a refresh token, or the phone's secure storage
      // failing. Nothing is shown about the cause; the user can try again.
      if (!mounted) return;
      setState(() => _busy = false);
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Something went wrong on the way. Try again.'),
        ),
      );
    }
  }

  Future<void> _resend() async {
    if (_resending) return;
    setState(() => _resending = true);
    try {
      await AppScope.of(context).api.auth
          .resendVerification(body: ResendRequest(email: _sentTo));
      if (!mounted) return;
      await context.push(Routes.checkInbox, extra: CheckInbox(email: _sentTo));
    } on DioException catch (error) {
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(ApiError.from(error).message)));
    } finally {
      if (mounted) setState(() => _resending = false);
    }
  }

  void _back() => context.canPop() ? context.pop() : context.go(Routes.welcome);

  @override
  Widget build(BuildContext context) {
    final waiting = _wait.running;
    final label = _busy
        ? 'Logging in'
        : waiting
        ? 'Try again in ${formatWait(_wait.remaining)}'
        : _banner == _Banner.network
        ? 'Try again'
        : 'Log in';
    return AuthForm(
      id: _id,
      eyebrow: 'WELCOME BACK',
      title: 'Log in',
      back: !_expired,
      onBack: _back,
      dock: [
        SubmitButton(
          id: '$_id.log-in',
          label: label,
          busy: _busy,
          icon: waiting
              ? Icons.timer_outlined
              : _banner == _Banner.network
              ? Icons.refresh
              : null,
          onPressed: waiting ? null : _logIn,
        ),
        AuthLink(
          id: '$_id.create-account',
          lead: 'New here?',
          label: 'Create account',
          onPressed: _busy ? null : () => context.push(Routes.createAccount),
        ),
      ],
      children: [
        ..._bannerFor(_banner),
        AutofillGroup(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              AuthField(
                id: '$_id.email',
                controller: _email,
                label: 'E-mail',
                error: _emailError,
                readOnly: _busy,
                keyboardType: TextInputType.emailAddress,
                autofillHints: const [AutofillHints.email],
                autocorrect: false,
                onSubmitted: (_) => _passwordFocus.requestFocus(),
              ),
              PasswordField(
                id: '$_id.password',
                showId: '$_id.show-password',
                controller: _password,
                focusNode: _passwordFocus,
                hint: 'Your password',
                error: _passwordError,
                errorStateId: _passwordError == _wrongCredentials
                    ? '$_id.wrong-e-mail-or-password'
                    : null,
                readOnly: _busy,
                onSubmitted: (_) => _logIn(),
              ),
            ],
          ),
        ),
        Align(
          alignment: Alignment.centerRight,
          child: TestId(
            '$_id.forgot-password',
            child: TextButton(
              onPressed: _busy
                  ? null
                  : () => context.push(
                      Routes.forgotPassword,
                      extra: _email.text.trim(),
                    ),
              child: const Text('Forgot password?'),
            ),
          ),
        ),
      ],
    );
  }

  List<Widget> _bannerFor(_Banner banner) => switch (banner) {
    _Banner.none => const [],
    _Banner.network => const [NetworkErrorBanner(screenId: _id)],
    _Banner.sessionExpired => const [
      AuthBanner(
        id: '$_id.session-expired',
        tone: BannerTone.info,
        icon: Icons.logout,
        title: "You've been logged out",
        text:
            'Your session ended, or you logged out on another device. '
            'Log in again to continue.',
      ),
    ],
    _Banner.tooMany => const [
      AuthBanner(
        id: '$_id.too-many-attempts',
        tone: BannerTone.danger,
        icon: Icons.lock_clock,
        title: 'Too many attempts',
        text: 'For your security, logging in is paused for a moment.',
      ),
    ],
    _Banner.notVerified => [
      AuthBanner(
        id: '$_id.e-mail-not-verified',
        tone: BannerTone.warning,
        icon: Icons.mark_email_unread_outlined,
        title: 'Verify your e-mail first',
        text: 'We sent a link to $_sentTo.',
        action: SubmitButton(
          id: '$_id.resend',
          label: 'Resend link',
          busy: _resending,
          onPressed: _resend,
        ),
      ),
    ],
  };
}
