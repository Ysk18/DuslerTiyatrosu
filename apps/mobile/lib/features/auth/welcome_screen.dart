import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/session/session_controller.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// M-AUTH-01: the first screen of a signed-out user (FR-01.17). The app has no guest browsing
/// (#56, question 7) and no Google sign-in for now, so it offers e-mail only. After an account
/// was deleted it says so once ("Your account was deleted.").
class WelcomeScreen extends StatefulWidget {
  const WelcomeScreen({super.key, required this.session});

  final SessionController session;

  @override
  State<WelcomeScreen> createState() => _WelcomeScreenState();
}

class _WelcomeScreenState extends State<WelcomeScreen> {
  @override
  void initState() {
    super.initState();
    if (widget.session.ended == SessionEnd.deleted) {
      widget.session.clearEnded();
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (!mounted) return;
        ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Your account was deleted.')),
        );
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return TestId(
      ScreenIds.welcome,
      child: Scaffold(
        body: SafeArea(
          child: Padding(
            padding: const EdgeInsets.all(SolarisSpacing.s6),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                const Spacer(),
                Text('SOLARIS', style: text.displayLarge),
                const SizedBox(height: SolarisSpacing.s2),
                Text(
                  'Your own small cinema. Log films, find your film twin, watch together.',
                  style: text.bodyLarge?.copyWith(
                    color: context.palette.textSecondary,
                  ),
                ),
                const Spacer(),
                TestId(
                  '${ScreenIds.welcome}.log-in',
                  child: FilledButton(
                    onPressed: () => context.push(Routes.logIn),
                    child: const Text('Log in with e-mail'),
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s3),
                TestId(
                  '${ScreenIds.welcome}.create-account',
                  child: OutlinedButton(
                    onPressed: () => context.push(Routes.createAccount),
                    child: const Text('Create account'),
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
