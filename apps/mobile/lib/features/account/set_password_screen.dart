import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/auth/models/forgot_password_request.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../auth/auth_parts.dart';
import '../auth/check_inbox_screen.dart' show resendCooldown;

const _id = ScreenIds.setPassword;

/// M-ACCOUNT-04 Set a password (FR-01.12), for an account without one. The API has no route that
/// sets a first password directly: the reset link sets it (identity spec §8.5, "A user without a
/// password can use the same flow to set one"). So this screen e-mails that link to the
/// account's address ("We'll e-mail you a link to set a password.") and says it was sent.
class SetPasswordScreen extends StatefulWidget {
  const SetPasswordScreen({super.key});

  @override
  State<SetPasswordScreen> createState() => _SetPasswordScreenState();
}

class _SetPasswordScreenState extends State<SetPasswordScreen> {
  final _cooldown = Countdown();
  bool _busy = false;
  bool _sent = false;

  @override
  void initState() {
    super.initState();
    _cooldown.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _cooldown.dispose();
    super.dispose();
  }

  Future<void> _send(String email) async {
    if (_busy || _cooldown.running) return;
    setState(() => _busy = true);
    try {
      await AppScope.of(context).api.auth
          .forgotPassword(body: ForgotPasswordRequest(email: email));
      if (!mounted) return;
      setState(() => _sent = true);
      _cooldown.start(resendCooldown);
    } on DioException catch (error) {
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(ApiError.from(error).message)));
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final email = AppScope.of(context).session.me?.email ?? '';
    final waiting = _cooldown.running;
    return AuthForm(
      id: _id,
      eyebrow: 'ACCOUNT',
      title: 'Set a password',
      sub: "We'll e-mail you a link to set a password.",
      dock: [
        SubmitButton(
          id: '$_id.send-link',
          label: waiting
              ? 'Resend in ${formatWait(_cooldown.remaining)}'
              : _sent
              ? 'Resend link'
              : 'Send link',
          busy: _busy,
          onPressed: waiting || email.isEmpty ? null : () => _send(email),
        ),
      ],
      children: [
        if (_sent)
          AuthBanner(
            id: '$_id.sent',
            tone: BannerTone.info,
            icon: Icons.mark_email_read_outlined,
            title: 'Check your inbox',
            text:
                "If there's an account for $email, we sent a link. It works for 30 minutes and "
                'opens in your browser.',
          ),
      ],
    );
  }
}
