import 'dart:async';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../core/session/session_controller.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';

const _id = ScreenIds.suspended;

/// Where a suspended user writes when they think it is a mistake (M-AUTH-08, UI-014).
const supportAddress = 'solaris.sinema@gmail.com';

/// M-AUTH-08 Account suspended: the only screen of a suspended account (FR-02.10). It replaces
/// the navigation on any `403 account_suspended`. That answer carries no reason or end, so the
/// screen asks the suspension notice once (BG-ID-04, UI-014) with what proved the account (the
/// refresh token the phone held, or the refused sign-in's e-mail and password or Google token;
/// `SessionController.suspensionNotice`) and shows "Until {date}." / "Until it's lifted." and the
/// reason card (`.suspended-with-reason`). Without a notice (after a restart, `404`, a failed
/// proof) it shows neither (`.suspended-no-reason`): "Until it's lifted." would be false for a
/// timed suspension. The support line names the project's address ([supportAddress]) and opens
/// the mail app.
class SuspendedScreen extends StatefulWidget {
  const SuspendedScreen({super.key, required this.session});

  final SessionController session;

  @override
  State<SuspendedScreen> createState() => _SuspendedScreenState();
}

class _SuspendedScreenState extends State<SuspendedScreen> {
  SuspensionNotice? _notice;

  static Future<void> _writeToSupport() async {
    try {
      await launchUrl(Uri(scheme: 'mailto', path: supportAddress));
    } on Object {
      // No mail app: the address stays on screen to copy.
    }
  }

  @override
  void initState() {
    super.initState();
    unawaited(
      widget.session.suspensionNotice().then((notice) {
        if (mounted && notice != null) setState(() => _notice = notice);
      }),
    );
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return PopScope(
      canPop: false,
      child: SolarisScaffold(
        id: _id,
        padding: const EdgeInsets.fromLTRB(
          formGutter,
          SolarisSpacing.s16,
          formGutter,
          SolarisSpacing.s6,
        ),
        bottomGutter: formGutter,
        bottomAction: Button.secondary(
          id: '$_id.log-out',
          label: 'Log out',
          icon: Symbols.logout_rounded,
          expand: true,
          onPressed: widget.session.signOut,
        ),
        body: SafeArea(
          bottom: false,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Container(
                width: SolarisSpacing.s16,
                height: SolarisSpacing.s16,
                decoration: BoxDecoration(
                  color: colors.surface2,
                  shape: BoxShape.circle,
                ),
                child: Icon(
                  Symbols.do_not_disturb_on_rounded,
                  size: 32,
                  color: colors.textSecondary,
                ),
              ),
              const SizedBox(height: SolarisSpacing.s5),
              Eyebrow('ACCOUNT SUSPENDED', color: colors.textSecondary),
              const SizedBox(height: SolarisSpacing.s2),
              Semantics(
                header: true,
                child: DisplayText(
                  'Your account is suspended',
                  style: type.displayL,
                ),
              ),
              const SizedBox(height: SolarisSpacing.s3),
              Text(
                "While your account is suspended, you can't use Solaris.",
                style: type.bodyL.copyWith(color: colors.textSecondary),
              ),
              if (_notice case final notice?) ...[
                const SizedBox(height: SolarisSpacing.s2),
                TestId(
                  '$_id.until',
                  child: Text(switch (notice.endsAt) {
                    final end? => 'Until ${formatDay(end)}.',
                    null => "Until it's lifted.",
                  }, style: type.bodyM.copyWith(color: colors.textSecondary)),
                ),
                const SizedBox(height: SolarisSpacing.s4),
                TestId(
                  '$_id.reason',
                  child: Container(
                    width: double.infinity,
                    padding: const EdgeInsets.symmetric(
                      horizontal: SolarisSpacing.s4,
                      vertical: SolarisSpacing.s3,
                    ),
                    decoration: BoxDecoration(
                      color: colors.surface1,
                      border: Border.all(color: colors.outlineSubtle),
                      borderRadius: BorderRadius.circular(SolarisRadius.m),
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          'REASON FROM THE SOLARIS TEAM',
                          semanticsLabel: 'Reason from the Solaris team',
                          style: type.monoS.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                        const SizedBox(height: SolarisSpacing.s1),
                        Text(
                          notice.reason,
                          style: type.bodyL.copyWith(color: colors.textPrimary),
                        ),
                      ],
                    ),
                  ),
                ),
              ],
              const SizedBox(height: SolarisSpacing.s4),
              // The whole line opens the mail app (48 dp tall), the address in accent.
              TestId(
                '$_id.support',
                child: Semantics(
                  link: true,
                  label: 'Think this is a mistake? Write to $supportAddress.',
                  excludeSemantics: true,
                  child: GestureDetector(
                    behavior: HitTestBehavior.opaque,
                    onTap: () => unawaited(_writeToSupport()),
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(
                        minHeight: SolarisSize.touchMin,
                      ),
                      child: Text.rich(
                        TextSpan(
                          text: 'Think this is a mistake? Write to ',
                          children: [
                            TextSpan(
                              text: supportAddress,
                              style: TextStyle(
                                color: colors.accentText,
                                decoration: TextDecoration.underline,
                                decorationColor: colors.accentText,
                              ),
                            ),
                            const TextSpan(text: '.'),
                          ],
                        ),
                        style: type.bodyM.copyWith(color: colors.textSecondary),
                      ),
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
