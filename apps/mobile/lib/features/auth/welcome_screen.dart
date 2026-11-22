import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';

/// M-AUTH-01: the first screen of a signed-out user. The app has no guest browsing (#56,
/// question 7). The poster wall and "Continue with Google" come with WBS-1.3.
class WelcomeScreen extends StatelessWidget {
  const WelcomeScreen({super.key});

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return TestId(
      ScreenIds.welcome,
      child: Scaffold(
        body: SafeArea(
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                const Spacer(),
                Text('SOLARIS', style: text.displayLarge),
                const SizedBox(height: 8),
                Text(
                  'Every profile is a small cinema.',
                  style: text.bodyLarge?.copyWith(
                    color: context.palette.textSecondary,
                  ),
                ),
                const Spacer(),
                TestId(
                  '${ScreenIds.welcome}.create-account',
                  child: FilledButton(
                    onPressed: () => context.push(Routes.createAccount),
                    child: const Text('Create account'),
                  ),
                ),
                const SizedBox(height: 12),
                TestId(
                  '${ScreenIds.welcome}.log-in',
                  child: OutlinedButton(
                    onPressed: () => context.push(Routes.logIn),
                    child: const Text('Log in'),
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
