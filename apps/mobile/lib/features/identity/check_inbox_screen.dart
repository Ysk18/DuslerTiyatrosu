import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';

const _id = ScreenIds.checkInbox;

/// The server lets a link be resent every 60 seconds (design A3 note).
const resendCooldown = Duration(seconds: 60);

enum InboxKind {
  /// After creating an account: the verification link (24 hours).
  verify,

  /// After "Forgot password?" or "Set a password": the reset link (30 minutes), M-AUTH-03.reset.
  reset,
}

/// What M-AUTH-03 shows: the address the link went to, and which link. The route opens only
/// with one (`routes.dart`).
class CheckInbox {
  const CheckInbox({required this.email, this.kind = InboxKind.verify});

  final String email;
  final InboxKind kind;
}

/// M-AUTH-03 Check your inbox (FR-01.1, FR-01.4, FR-01.5, FR-01.12): the "ADMIT ONE" ticket with
/// the address and how long the link works, two notes, and Resend (60 s after each link). The
/// link opens in the browser (the app has no deep links yet), so the user comes back and logs in.
///
/// The design's "Open mail app" is not built: opening the mail app's inbox needs an Android
/// intent / iOS chooser plugin the app does not have (`mailto:` would open a new message).
class CheckInboxScreen extends StatefulWidget {
  const CheckInboxScreen({super.key, required this.inbox});

  final CheckInbox inbox;

  @override
  State<CheckInboxScreen> createState() => _CheckInboxScreenState();
}

class _CheckInboxScreenState extends State<CheckInboxScreen> {
  final _cooldown = WaitCountdown();
  bool _sending = false;

  bool get _reset => widget.inbox.kind == InboxKind.reset;
  String get _email => widget.inbox.email;

  @override
  void initState() {
    super.initState();
    _cooldown
      ..addListener(_tick)
      ..start(resendCooldown);
  }

  void _tick() => setState(() {});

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
      showToast(context, ApiError.from(error).message, kind: ToastKind.error);
    } finally {
      if (mounted) setState(() => _sending = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final waiting = _cooldown.running;
    final wait = 'Resend in ${formatWait(_cooldown.remaining)}';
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
          context.canPop() ? context.pop() : context.go(Paths.welcome),
      dock: _reset
          ? [
              Button.secondary(
                id: '$_id.back-to-log-in',
                label: 'Back to log in',
                expand: true,
                onPressed: () => unawaited(context.push(Paths.logIn)),
              ),
              LinkLine(
                id: '$_id.resend',
                lead: 'No e-mail?',
                label: waiting ? wait : 'Resend link',
                onPressed: waiting || _sending ? null : _resend,
              ),
            ]
          : [
              Button.secondary(
                id: '$_id.resend',
                label: waiting ? wait : 'Resend link',
                loading: _sending,
                loadingLabel: 'Sending',
                expand: true,
                onPressed: waiting ? null : _resend,
              ),
              LinkLine(
                id: '$_id.change-email',
                lead: 'Wrong e-mail?',
                label: 'Change it',
                onPressed: () => context.canPop()
                    ? context.pop()
                    : context.go(Paths.createAccount),
              ),
              LinkLine(
                id: '$_id.log-in',
                lead: 'Already verified?',
                label: 'Log in',
                onPressed: () => unawaited(context.push(Paths.logIn)),
              ),
            ],
      children: [
        TicketCard(
          id: '$_id.ticket',
          eyebrow: _reset
              ? 'Admit one · New password'
              : 'Admit one · Verify e-mail',
          title: _email,
          plainTitle: true,
          venue: _reset
              ? 'Link valid for 30 minutes'
              : 'Link valid for 24 hours',
          weekday: '',
          day: _reset ? '30' : '24',
          time: _reset ? 'Minutes' : 'Hours',
        ),
        const SizedBox(height: SolarisSpacing.s5),
        if (_reset)
          const _Note(
            icon: Symbols.open_in_browser_rounded,
            text:
                'The link opens in your browser. Set your new password there, then come back '
                'and log in.',
          )
        else
          const _Note(
            icon: Symbols.mark_email_read_rounded,
            text: 'We sent you a link. Open it to verify your e-mail and activate your account.',
          ),
        _Note(
          icon: Symbols.search_rounded,
          text: _reset
              ? 'Nothing after a few minutes? Check spam, or resend.'
              : "Can't find it? Check spam or promotions.",
        ),
      ],
    );
  }
}

/// A note with its icon under the ticket.
class _Note extends StatelessWidget {
  const _Note({required this.icon, required this.text});

  final IconData icon;
  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return Padding(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(icon, size: 20, color: colors.textSecondary),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(
            child: Text(
              text,
              style: context.type.bodyM.copyWith(color: colors.textSecondary),
            ),
          ),
        ],
      ),
    );
  }
}
