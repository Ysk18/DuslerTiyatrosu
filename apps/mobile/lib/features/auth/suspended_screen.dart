import 'package:flutter/material.dart';

import '../../app/screen_ids.dart';
import '../../core/session/session_controller.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// M-AUTH-08: the only screen of a suspended account (FR-02.10). It replaces the navigation on
/// any `403 account_suspended`. The API sends no end date or reason with that answer, so this is
/// always `.suspended-no-reason` ("Until it's lifted.").
class SuspendedScreen extends StatelessWidget {
  const SuspendedScreen({super.key, required this.session});

  final SessionController session;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    return TestId(
      ScreenIds.suspended,
      child: Scaffold(
        body: SafeArea(
          child: Padding(
            padding: const EdgeInsets.all(SolarisSpacing.s6),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                const Spacer(),
                Icon(
                  Icons.do_not_disturb_on_outlined,
                  size: SolarisSpacing.s12,
                  color: palette.dangerText,
                ),
                const SizedBox(height: SolarisSpacing.s4),
                Text(
                  'ACCOUNT SUSPENDED',
                  style: text.labelSmall?.copyWith(color: palette.dangerText),
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: SolarisSpacing.s2),
                Text(
                  'Your account is suspended',
                  style: text.displaySmall,
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: SolarisSpacing.s2),
                Text(
                  "Until it's lifted.",
                  style: text.bodyMedium?.copyWith(
                    color: palette.textSecondary,
                  ),
                  textAlign: TextAlign.center,
                ),
                const Spacer(),
                TestId(
                  '${ScreenIds.suspended}.log-out',
                  child: OutlinedButton.icon(
                    onPressed: session.signOut,
                    icon: const Icon(Icons.logout),
                    label: const Text('Log out'),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
