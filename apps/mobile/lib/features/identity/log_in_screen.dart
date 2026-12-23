import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/session_controller.dart';
import '../../design/design.dart';
import 'check_inbox_screen.dart';
import 'google.dart';
import 'parts.dart';

const _id = ScreenIds.logIn;

/// One message for an unknown e-mail and a wrong password (M-AUTH-04.wrong-e-mail-or-password).
const _wrongCredentials = 'E-mail or password is incorrect.';

enum _Notice { none, notVerified, tooMany, network, sessionExpired, failed }

/// M-AUTH-04 Log in with e-mail and password (FR-01.7, FR-01.17, FR-01.18), with Continue with
/// Google first when this phone can. States: `.wrong-e-mail-or-password` (one message for an
/// unknown e-mail and a wrong password, the password is kept), `.e-mail-not-verified` (resend),
/// `.too-many-attempts` (the button counts down `Retry-After`), `.logging-in` (read-only fields),
/// `.network-error`, `.session-expired` (after a rejected refresh, with the e-mail prefilled and
/// no Back). Success needs no navigation: the router moves a signed-in user to Home.
class LogInScreen extends StatefulWidget {
  const LogInScreen({super.key, required this.session});

  final SessionController session;

  @override
  State<LogInScreen> createState() => _LogInScreenState();
}

class _LogInScreenState extends State<LogInScreen>
    with GoogleSignInFlow<LogInScreen> {
  // Prefilled only when the session ended without the user's choice (expired, or logged out of
  // all devices), never after logging out or deleting the account.
  late final TextEditingController _email;
  final _password = TextEditingController();
  final _passwordFocus = FocusNode();
  late final bool _expired;
  late _Notice _notice;
  bool _busy = false;
  bool _resending = false;

  /// The last `429`: when to try again, the address it was for, and the server's `Retry-After` for
  /// the banner's words (UI-122). It stops that address only; the banner goes with the wait.
  DateTime? _retryAt;
  String _limitedEmail = '';
  Duration? _wait;
  final _limit = WaitCountdown();
  String? _emailError;
  String? _passwordError;
  String _sentTo = '';

  @override
  void initState() {
    super.initState();
    _limit.addListener(_limitTicked);
    // Said once: a Log in opened later (from Create account) is the plain one, with Back.
    final ended = widget.session.takeEndToTell();
    _expired = ended == SessionEnd.expired;
    _notice = _expired ? _Notice.sessionExpired : _Notice.none;
    _email = TextEditingController(
      text: switch (ended) {
        SessionEnd.expired ||
        SessionEnd.loggedOutEverywhere => widget.session.lastEmail ?? '',
        _ => '',
      },
    );
  }

  bool _wasLimited = false;

  /// Only the start and the end of the wait change the page (the button counts by itself).
  void _limitTicked() {
    if (_limit.running == _wasLimited) return;
    setState(() => _wasLimited = _limit.running);
  }

  bool get _limited =>
      _limit.running && _email.text.trim().toLowerCase() == _limitedEmail;

  @override
  void dispose() {
    _limit.dispose();
    _email.dispose();
    _password.dispose();
    _passwordFocus.dispose();
    super.dispose();
  }

  Future<void> _logIn() async {
    if (_busy || _limited) return;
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
    setState(() {
      _busy = true;
      googleProblem = null;
    });
    try {
      await widget.session.logIn(email: email, password: _password.text);
      TextInput.finishAutofillContext();
      // The router moves the user to Home; this screen is gone.
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        _notice = _Notice.none;
        switch (failure) {
          case ApiError(isNetwork: true):
            _notice = _Notice.network;
          case ApiError(status: 401):
            _passwordError = _wrongCredentials;
          case ApiError(code: 'email_not_verified'):
            _notice = _Notice.notVerified;
            _sentTo = email;
          case ApiError(code: 'rate_limited'):
            _notice = _Notice.tooMany;
            _wait = failure.retryAfter;
            _retryAt = retryAt(failure.retryAfter);
            _limitedEmail = email.toLowerCase();
          case ApiError(code: 'account_suspended'):
            break; // The session shows M-AUTH-08.
          default:
            _passwordError = sentence(failure.message);
        }
      });
      if (failure.code == 'rate_limited') {
        _limit.start(_retryAt!.difference(DateTime.now()));
      }
    } on Object {
      // Not an API answer: a login answer without a refresh token, or the phone's secure storage
      // failing. Nothing is said about the cause; the user can try again.
      if (!mounted) return;
      setState(() {
        _busy = false;
        _notice = _Notice.failed;
      });
    }
  }

  Future<void> _resend() async {
    if (_resending) return;
    setState(() => _resending = true);
    try {
      await AppScope.of(context).api.auth
          .resendVerification(body: ResendRequest(email: _sentTo));
      if (!mounted) return;
      await context.push(Paths.checkInbox, extra: CheckInbox(email: _sentTo));
    } on DioException catch (error) {
      if (!mounted) return;
      showToast(context, ApiError.from(error).message, kind: ToastKind.error);
    } finally {
      if (mounted) setState(() => _resending = false);
    }
  }

  void _back() => context.canPop() ? context.pop() : context.go(Paths.welcome);

  @override
  Widget build(BuildContext context) {
    final google = AppScope.maybeOf(context)?.google.available ?? false;
    final problem = googleProblem;
    final locked = _busy || googleBusy;
    return AuthForm(
      id: _id,
      eyebrow: 'WELCOME BACK',
      title: 'Log in',
      back: !_expired,
      onBack: _back,
      dock: [
        Button.primary(
          id: '$_id.log-in',
          label: _notice == _Notice.network ? 'Try again' : 'Log in',
          icon: _notice == _Notice.network ? Symbols.refresh_rounded : null,
          loading: _busy,
          loadingLabel: 'Logging in',
          rateLimitedUntil: _limited ? _retryAt : null,
          expand: true,
          onPressed: googleBusy ? null : _logIn,
        ),
        LinkLine(
          id: '$_id.create-account',
          lead: 'New here?',
          label: 'Create account',
          onPressed: locked
              ? null
              : () => unawaited(context.push(Paths.createAccount)),
        ),
      ],
      children: [
        ..._notices(),
        if (problem != null)
          GoogleProblemNotice(
            screenId: _id,
            problem: problem,
            wait: googleWait,
          ),
        // The keyboard needs the room: the fields stay in view (M-AUTH-04.keyboard-open).
        if (google && (googleBusy || !keyboardOpen(context))) ...[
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
                  controller: _email,
                  label: 'E-mail',
                  errorText: _emailError,
                  readOnly: locked,
                  keyboardType: TextInputType.emailAddress,
                  textInputAction: TextInputAction.next,
                  autofillHints: locked ? null : const [AutofillHints.email],
                  // A fixed field loses its error (UI-058); a wait is the old address's.
                  onChanged: (_) => setState(() => _emailError = null),
                  onSubmitted: (_) => _passwordFocus.requestFocus(),
                ),
              ),
              _wrongState(
                SolarisTextField(
                  id: '$_id.password',
                  kind: TextFieldKind.password,
                  controller: _password,
                  focusNode: _passwordFocus,
                  label: 'Password',
                  hint: 'Your password',
                  errorText: _passwordError,
                  readOnly: locked,
                  textInputAction: TextInputAction.done,
                  autofillHints: locked ? null : const [AutofillHints.password],
                  onChanged: (_) {
                    if (_passwordError != null) {
                      setState(() => _passwordError = null);
                    }
                  },
                  onSubmitted: (_) => _logIn(),
                ),
              ),
            ],
          ),
        ),
        Align(
          alignment: Alignment.centerRight,
          child: TextLink(
            id: '$_id.forgot-password',
            label: 'Forgot password?',
            onPressed: locked
                ? null
                : () => unawaited(
                    context.push(
                      Paths.forgotPassword,
                      extra: _email.text.trim(),
                    ),
                  ),
          ),
        ),
      ],
    );
  }

  /// The design's state id (`.wrong-e-mail-or-password`) around the password and its error, for
  /// the acceptance tests.
  Widget _wrongState(Widget field) => _passwordError == _wrongCredentials
      ? withTestId('$_id.wrong-e-mail-or-password', field)
      : field;

  List<Widget> _notices() => switch (_notice) {
    _Notice.none => const [],
    _Notice.network => const [NetworkErrorNotice(screenId: _id)],
    _Notice.failed => const [
      SolarisBanner.inline(
        id: '$_id.error',
        tone: BannerTone.danger,
        icon: Symbols.error_rounded,
        title: 'Something went wrong on the way. Try again.',
      ),
    ],
    _Notice.sessionExpired => const [
      SolarisBanner.inline(
        id: '$_id.session-expired',
        tone: BannerTone.info,
        icon: Symbols.logout_rounded,
        title: "You've been logged out",
        text:
            'Your session ended, or you logged out on another device. '
            'Log in again to continue.',
      ),
    ],
    // UI-122: the same wait as the countdown, in words; said once, not every second.
    _Notice.tooMany when !_limited => const [],
    _Notice.tooMany => [
      SolarisBanner.inline(
        id: '$_id.too-many-attempts',
        tone: BannerTone.danger,
        icon: Symbols.lock_clock_rounded,
        title: 'Too many attempts',
        text: 'Try again in ${waitInWords(_wait)}.',
      ),
    ],
    _Notice.notVerified => [
      SolarisBanner.inline(
        id: '$_id.e-mail-not-verified',
        tone: BannerTone.warning,
        icon: Symbols.mark_email_unread_rounded,
        title: 'Verify your e-mail first',
        text: 'We sent a link to $_sentTo.',
        action: NoticeAction(
          id: '$_id.resend',
          label: 'Resend link',
          busy: _resending,
          onPressed: _resend,
        ),
      ),
    ],
  };
}
