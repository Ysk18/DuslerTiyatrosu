import 'package:flutter/material.dart';

import '../../app/screen_ids.dart';
import '../../core/session/session_controller.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';

/// M-AUTH-08: the only screen of a suspended account. The end date and the reason come with
/// WBS-1.3.
class SuspendedScreen extends StatelessWidget {
  const SuspendedScreen({super.key, required this.session});

  final SessionController session;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return TestId(
      ScreenIds.suspended,
      child: Scaffold(
        body: SafeArea(
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Text(
                  'Your account is suspended',
                  style: text.titleLarge,
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: 8),
                Text(
                  "Until it's lifted.",
                  style: text.bodyMedium?.copyWith(
                    color: context.palette.textSecondary,
                  ),
                  textAlign: TextAlign.center,
                ),
                const SizedBox(height: 24),
                TestId(
                  '${ScreenIds.suspended}.log-out',
                  child: OutlinedButton(
                    onPressed: session.signOut,
                    child: const Text('Log out'),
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
