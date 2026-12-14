import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/auth/models/forgot_password_request.dart';
import '../../api/generated/auth/models/resend_request.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'auth_parts.dart';

const _id = ScreenIds.checkInbox;

/// The server lets a link be resent every 60 seconds (design A3 note).
const resendCooldown = Duration(seconds: 60);

enum InboxKind {
  /// After creating an account: the verification link (24 hours).
  verify,

  /// After "Forgot password?" or "Set a password": the reset link (30 minutes), M-AUTH-03.reset.
  reset,
}

/// What M-AUTH-03 shows: the address the link went to, and which link.
class CheckInbox {
  const CheckInbox({required this.email, this.kind = InboxKind.verify});

  final String email;
  final InboxKind kind;
}

/// M-AUTH-03 Check your inbox (FR-01.1, FR-01.4, FR-01.5, FR-01.12). The link opens in the
/// browser (no app links yet), so the user comes back and logs in. "Resend link" waits
/// [resendCooldown] after each link. The design's "Open mail app" needs a platform plugin and is
/// left out.
class CheckInboxScreen extends StatefulWidget {
  const CheckInboxScreen({super.key, required this.inbox});

  final CheckInbox inbox;

  @override
  State<CheckInboxScreen> createState() => _CheckInboxScreenState();
}

class _CheckInboxScreenState extends State<CheckInboxScreen> {
  final _cooldown = Countdown();
  bool _sending = false;

  bool get _reset => widget.inbox.kind == InboxKind.reset;
  String get _email => widget.inbox.email;

  @override
  void initState() {
    super.initState();
    _cooldown
      ..addListener(() => setState(() {}))
      ..start(resendCooldown);
  }

  @override
  void dispose() {
    _cooldown.dispose();
    super.dispose();
  }

  Future<void> _resend() async {
    if (_sending || _cooldown.running) return;
    setState(() => _sending = true);
    final auth = AppScope.of(context).api.auth;
    try {
      if (_reset) {
        await auth.forgotPassword(body: ForgotPasswordRequest(email: _email));
      } else {
        await auth.resendVerification(body: ResendRequest(email: _email));
      }
      if (!mounted) return;
      _cooldown.start(resendCooldown);
    } on DioException catch (error) {
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(ApiError.from(error).message)));
    } finally {
      if (mounted) setState(() => _sending = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final waiting = _cooldown.running;
    final resendLabel = waiting
        ? 'Resend in ${formatWait(_cooldown.remaining)}'
        : 'Resend link';
    final resend = SubmitButton(
      id: '$_id.resend',
      label: resendLabel,
      busy: _sending,
      onPressed: waiting ? null : _resend,
    );
    return AuthForm(
      id: _id,
      eyebrow: _reset ? 'PASSWORD RESET' : 'ONE MORE STEP',
      title: 'Check your inbox',
      sub: _reset
          ? "If there's an account for $_email, we sent a link. It works for 30 minutes and "
                'opens in your browser.'
          : "We sent a link to $_email. It works for 24 hours. If you don't verify within 7 "
                'days, the account is removed.',
      onBack: () =>
          context.canPop() ? context.pop() : context.go(Routes.welcome),
      dock: _reset
          ? [
              TestId(
                '$_id.back-to-log-in',
                child: OutlinedButton(
                  onPressed: () => context.go(Routes.logIn),
                  child: const Text('Back to log in'),
                ),
              ),
              resend,
            ]
          : [
              resend,
              AuthLink(
                id: '$_id.change-email',
                lead: 'Wrong e-mail?',
                label: 'Change it',
                onPressed: () => context.canPop()
                    ? context.pop()
                    : context.go(Routes.createAccount),
              ),
              AuthLink(
                id: '$_id.log-in',
                lead: 'Already verified?',
                label: 'Log in',
                onPressed: () => context.go(Routes.logIn),
              ),
            ],
      children: [
        _Ticket(
          kind: _reset
              ? 'ADMIT ONE · NEW PASSWORD'
              : 'ADMIT ONE · VERIFY E-MAIL',
          email: _email,
          valid: _reset
              ? 'Link valid for 30 minutes'
              : 'Link valid for 24 hours',
        ),
        const SizedBox(height: SolarisSpacing.s4),
        if (_reset)
          const _Tip(
            icon: Icons.open_in_browser,
            text:
                'The link opens in your browser. Set your new password there, then come back '
                'and log in.',
          )
        else
          const _Tip(
            icon: Icons.mark_email_read_outlined,
            text: 'We sent you a link. Open it to verify your e-mail and activate your account.',
          ),
        const _Tip(
          icon: Icons.search,
          text: "Can't find it? Check spam or promotions.",
        ),
      ],
    );
  }
}

/// The "ADMIT ONE" ticket with the address and how long the link works.
class _Ticket extends StatelessWidget {
  const _Ticket({required this.kind, required this.email, required this.valid});

  final String kind;
  final String email;
  final String valid;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    return Container(
      padding: const EdgeInsets.all(SolarisSpacing.s4),
      decoration: BoxDecoration(
        color: palette.surface2,
        borderRadius: BorderRadius.circular(SolarisRadius.ticket),
        border: Border.all(color: palette.outlineSubtle),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            kind,
            style: text.labelSmall?.copyWith(color: palette.accentText),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Text(email, style: text.titleMedium),
          const SizedBox(height: SolarisSpacing.s1),
          Text(
            valid,
            style: text.bodyMedium?.copyWith(color: palette.textSecondary),
          ),
        ],
      ),
    );
  }
}

class _Tip extends StatelessWidget {
  const _Tip({required this.icon, required this.text});

  final IconData icon;
  final String text;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Padding(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s3),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(icon, size: SolarisSpacing.s5, color: palette.textSecondary),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(
            child: Text(
              text,
              style: Theme.of(context).textTheme.bodyMedium
                  ?.copyWith(color: palette.textSecondary),
            ),
          ),
        ],
      ),
    );
  }
}
