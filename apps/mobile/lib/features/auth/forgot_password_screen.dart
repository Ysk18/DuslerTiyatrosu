import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/auth/models/forgot_password_request.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import 'auth_parts.dart';
import 'check_inbox_screen.dart';

const _id = ScreenIds.forgotPassword;

/// M-AUTH-07 Forgot password (FR-01.12). Whatever the e-mail, a `202` leads to the same next
/// screen (M-AUTH-03.reset): the API answers it for known and unknown addresses. A server error
/// or no network keeps the form with an error for a retry. The new password is set on the web
/// page the link opens.
class ForgotPasswordScreen extends StatefulWidget {
  const ForgotPasswordScreen({super.key, this.email = ''});

  /// The e-mail typed on Log in, if any.
  final String email;

  @override
  State<ForgotPasswordScreen> createState() => _ForgotPasswordScreenState();
}

class _ForgotPasswordScreenState extends State<ForgotPasswordScreen> {
  late final _email = TextEditingController(text: widget.email);
  String? _emailError;
  bool _busy = false;
  bool _offline = false;
  bool _failed = false;

  @override
  void dispose() {
    _email.dispose();
    super.dispose();
  }

  Future<void> _send() async {
    if (_busy) return;
    final email = _email.text.trim();
    setState(() {
      _emailError = emailError(email);
      _offline = false;
      _failed = false;
    });
    if (_emailError != null) return;
    setState(() => _busy = true);
    try {
      await AppScope.of(context).api.auth
          .forgotPassword(body: ForgotPasswordRequest(email: email));
    } on DioException catch (error) {
      final failure = ApiError.from(error);
      if (!mounted) return;
      if (failure.isNetwork) {
        setState(() {
          _busy = false;
          _offline = true;
        });
        return;
      }
      if (failure.code == 'validation') {
        setState(() {
          _busy = false;
          _emailError = 'Enter an e-mail like name@example.com';
        });
        return;
      }
      // The API answers 202 for every case it handles (unknown e-mail, rate limit, mail outage),
      // so anything else is a real failure: say so and keep the form for a retry.
      setState(() {
        _busy = false;
        _failed = true;
      });
      return;
    }
    if (!mounted) return;
    context.pushReplacement(
      Routes.checkInbox,
      extra: CheckInbox(email: email, kind: InboxKind.reset),
    );
  }

  @override
  Widget build(BuildContext context) => AuthForm(
    id: _id,
    eyebrow: 'PASSWORD RESET',
    title: 'Forgot password?',
    sub: "Enter your e-mail and we'll send you a link to set a new one.",
    onBack: () => context.canPop() ? context.pop() : context.go(Routes.logIn),
    dock: [
      SubmitButton(
        id: '$_id.send-link',
        label: _busy ? 'Sending link' : 'Send link',
        busy: _busy,
        onPressed: _send,
      ),
    ],
    children: [
      if (_offline) const NetworkErrorBanner(screenId: _id),
      if (_failed)
        const AuthBanner(
          id: '$_id.error',
          tone: BannerTone.danger,
          icon: Icons.error_outline,
          title: 'Something went wrong on the way. Try again.',
        ),
      AuthField(
        id: '$_id.email',
        controller: _email,
        label: 'E-mail',
        error: _emailError,
        readOnly: _busy,
        keyboardType: TextInputType.emailAddress,
        autofillHints: const [AutofillHints.email],
        autocorrect: false,
        textInputAction: TextInputAction.send,
        onSubmitted: (_) => _send(),
      ),
    ],
  );
}
