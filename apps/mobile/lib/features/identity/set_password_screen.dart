import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import 'check_inbox_screen.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';

const _id = ScreenIds.setPassword;

/// M-ACCOUNT-04 Set a password (FR-01.12), for an account without one. The design asks for the
/// new password here, but the API has no route that sets a first password directly: the reset
/// link sets it (identity spec §8.5, "A user without a password can use the same flow to set
/// one"). So this screen e-mails that link to the account's address ("We'll e-mail you a link to
/// set a password.") and says it was sent.
class SetPasswordScreen extends StatefulWidget {
  const SetPasswordScreen({super.key});

  @override
  State<SetPasswordScreen> createState() => _SetPasswordScreenState();
}

class _SetPasswordScreenState extends State<SetPasswordScreen> {
  final _cooldown = WaitCountdown();
  bool _busy = false;
  bool _sent = false;

  bool _loaded = false;

  @override
  void initState() {
    super.initState();
    _cooldown.addListener(_tick);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    // The link goes to the account's address: read the account when this app run has not.
    if (!_loaded) {
      _loaded = true;
      if (AppScope.of(context).session.me == null) unawaited(loadMe(context));
    }
  }

  void _tick() => setState(() {});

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
      showToast(context, ApiError.from(error).message, kind: ToastKind.error);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final session = AppScope.of(context).session;
    return ListenableBuilder(
      listenable: session,
      builder: (context, _) => _form(session.me?.email ?? ''),
    );
  }

  Widget _form(String email) {
    final waiting = _cooldown.running;
    return AuthForm(
      id: _id,
      onBack: () => leaveTo(context, Paths.account),
      eyebrow: 'ACCOUNT',
      title: 'Set a password',
      sub: "We'll e-mail you a link to set a password.",
      dock: [
        Button.primary(
          id: '$_id.send-link',
          label: waiting
              ? 'Resend in ${formatWait(_cooldown.remaining)}'
              : _sent
              ? 'Resend link'
              : 'Send link',
          loading: _busy,
          loadingLabel: 'Sending link',
          expand: true,
          onPressed: waiting || email.isEmpty ? null : () => _send(email),
        ),
      ],
      children: [
        if (email.isNotEmpty && !_sent)
          Text(
            'Then you can also log in with $email and this password.',
            style: context.type.bodyM.copyWith(
              color: context.colors.textSecondary,
            ),
          ),
        if (_sent)
          SolarisBanner.inline(
            id: '$_id.sent',
            tone: BannerTone.info,
            icon: Symbols.mark_email_read_rounded,
            title: 'Check your inbox',
            text:
                "If there's an account for $email, we sent a link. It works for 30 minutes and "
                'opens in your browser.',
          ),
      ],
    );
  }
}
