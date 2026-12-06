import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../app/app_scope.dart';
import '../../core/api/api_error.dart';
import '../../core/session/google_auth.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'auth_parts.dart';

// Google sign-in on M-AUTH-01 and M-AUTH-02 (design/mobile/auth.dc.html, rows B and F).

/// "Continue with Google". While [busy] it shows progress and ignores taps.
///
/// The design asks for Google's own button (dark pill with the official "G"); the theme has no
/// Google tokens yet, so this uses the outlined button of the theme with a "G" mark.
class GoogleButton extends StatelessWidget {
  const GoogleButton({
    super.key,
    required this.id,
    required this.onPressed,
    this.busy = false,
    this.label = 'Continue with Google',
  });

  final String id;
  final VoidCallback? onPressed;
  final bool busy;
  final String label;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return TestId(
      id,
      child: OutlinedButton(
        onPressed: busy ? () {} : onPressed,
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (busy)
              const SizedBox.square(
                dimension: SolarisSpacing.s4,
                child: CircularProgressIndicator(strokeWidth: 2),
              )
            else
              ExcludeSemantics(child: Text('G', style: text.titleMedium)),
            const SizedBox(width: SolarisSpacing.s2),
            Flexible(child: Text(label)),
          ],
        ),
      ),
    );
  }
}

/// The divider between Google and the e-mail form: "or with e-mail".
class OrWithEmail extends StatelessWidget {
  const OrWithEmail({super.key});

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final line = Expanded(child: Divider(color: palette.outlineSubtle));
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s4),
      child: Row(
        children: [
          line,
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s3),
            child: Text(
              'or with e-mail',
              style: Theme.of(context).textTheme.bodySmall
                  ?.copyWith(color: palette.textTertiary),
            ),
          ),
          line,
        ],
      ),
    );
  }
}

/// Why a Google sign-in did not go through.
enum GoogleProblem { failed, otherAccount, limited, offline }

/// `<screen>.google-failed`: the banner stays until the next action; the Google button is the
/// retry.
class GoogleProblemBanner extends StatelessWidget {
  const GoogleProblemBanner({
    super.key,
    required this.screenId,
    required this.problem,
  });

  final String screenId;
  final GoogleProblem problem;

  @override
  Widget build(BuildContext context) => switch (problem) {
    GoogleProblem.offline => NetworkErrorBanner(screenId: screenId),
    GoogleProblem.limited => AuthBanner(
      id: '$screenId.google-failed',
      tone: BannerTone.danger,
      icon: Icons.timer_outlined,
      title: 'Too many attempts',
      text: 'For your security, signing in is paused for a moment.',
    ),
    GoogleProblem.otherAccount => AuthBanner(
      id: '$screenId.google-failed',
      tone: BannerTone.danger,
      icon: Icons.error_outline,
      title: "Couldn't sign in with Google",
      text:
          "An account with this e-mail exists, and this Google account isn't "
          'connected to it. Log in with your e-mail.',
    ),
    GoogleProblem.failed => AuthBanner(
      id: '$screenId.google-failed',
      tone: BannerTone.danger,
      icon: Icons.error_outline,
      title: "Couldn't sign in with Google",
      text: 'Something went wrong on the way. Try again, or use your e-mail.',
    ),
  };
}

/// "Google sign-in was cancelled." (`<screen>.google-cancelled`): a neutral note for 4 seconds.
void showGoogleCancelled(ScaffoldMessengerState messenger, String screenId) {
  messenger.showSnackBar(
    SnackBar(
      duration: const Duration(seconds: 4),
      content: TestId(
        '$screenId.google-cancelled',
        child: const Text('Google sign-in was cancelled.'),
      ),
    ),
  );
}

/// The Google sign-in of an entry screen: [googleBusy] while the picker or the API works,
/// [googleProblem] after a failure. On success the session signs in and the router moves on
/// (to M-AUTH-06 after a first sign-in).
mixin GoogleSignInFlow<T extends StatefulWidget> on State<T> {
  bool googleBusy = false;
  GoogleProblem? googleProblem;

  Future<void> continueWithGoogle(String screenId) async {
    if (googleBusy) return;
    final scope = AppScope.of(context);
    final messenger = ScaffoldMessenger.of(context);
    setState(() {
      googleBusy = true;
      googleProblem = null;
    });
    GoogleProblem? problem;
    try {
      final token = await scope.google.idToken();
      await scope.session.signInWithGoogle(token);
    } on GoogleSignInFailed catch (failure) {
      if (failure.reason == GoogleFailure.cancelled) {
        showGoogleCancelled(messenger, screenId);
      } else {
        problem = GoogleProblem.failed;
      }
    } on DioException catch (error) {
      problem = switch (ApiError.from(error)) {
        // The session moved to the suspended screen.
        ApiError(code: 'account_suspended') => null,
        ApiError(isNetwork: true) => GoogleProblem.offline,
        ApiError(status: 409) => GoogleProblem.otherAccount,
        ApiError(code: 'rate_limited') => GoogleProblem.limited,
        _ => GoogleProblem.failed,
      };
    } on Object {
      // An unexpected error (a plugin error, an answer without a refresh token): the button
      // must not stay busy.
      problem = GoogleProblem.failed;
    }
    if (!mounted) return;
    setState(() {
      googleBusy = false;
      googleProblem = problem;
    });
  }
}
