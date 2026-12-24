import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../app/app_scope.dart';
import '../../core/api/api_error.dart';
import '../../core/session/google_auth.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';

// Google sign-in on M-AUTH-01, M-AUTH-02 and M-AUTH-04 (design/mobile/auth.dc.html, rows B and F).

/// The divider between Google and the e-mail form: "or with e-mail".
class OrWithEmail extends StatelessWidget {
  const OrWithEmail({super.key});

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final line = Expanded(
      child: Divider(color: colors.outlineSubtle, height: 1),
    );
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s4),
      child: Row(
        children: [
          line,
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s3),
            child: Text(
              'or with e-mail',
              style: context.type.bodyM.copyWith(color: colors.textTertiary),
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

/// `<screen>.google-failed`: the notice stays until the next action; the Google button is the
/// retry.
class GoogleProblemNotice extends StatelessWidget {
  const GoogleProblemNotice({
    super.key,
    required this.screenId,
    required this.problem,
    this.wait,
  });

  final String screenId;
  final GoogleProblem problem;

  /// The `Retry-After` of a [GoogleProblem.limited] answer (UI-122).
  final Duration? wait;

  @override
  Widget build(BuildContext context) => switch (problem) {
    GoogleProblem.offline => NetworkErrorNotice(screenId: screenId),
    GoogleProblem.limited => SolarisBanner.inline(
      id: '$screenId.google-failed',
      tone: BannerTone.danger,
      icon: Symbols.timer_rounded,
      title: 'Too many attempts',
      text: 'Try again in ${waitInWords(wait)}.',
    ),
    GoogleProblem.otherAccount => SolarisBanner.inline(
      id: '$screenId.google-failed',
      tone: BannerTone.danger,
      icon: Symbols.error_rounded,
      title: "Couldn't sign in with Google",
      text:
          "Google can't open an account with this e-mail here. Log in or sign up "
          'with your e-mail, then connect Google in Account.',
    ),
    GoogleProblem.failed => SolarisBanner.inline(
      id: '$screenId.google-failed',
      tone: BannerTone.danger,
      icon: Symbols.error_rounded,
      title: "Couldn't sign in with Google",
      text: 'Something went wrong on the way. Try again, or use your e-mail.',
    ),
  };
}

/// The Google sign-in of an entry screen: [googleBusy] while the picker or the API works,
/// [googleProblem] after a failure. On success the session signs in and the router moves on
/// (to M-AUTH-06 after a first sign-in). The ID token is never logged or stored.
mixin GoogleSignInFlow<T extends StatefulWidget> on State<T> {
  bool googleBusy = false;
  GoogleProblem? googleProblem;

  /// The `Retry-After` of a rate-limited Google sign-in, for [GoogleProblemNotice.wait].
  Duration? googleWait;

  Future<void> continueWithGoogle(String screenId) async {
    if (googleBusy) return;
    final scope = AppScope.of(context);
    setState(() {
      googleBusy = true;
      googleProblem = null;
    });
    GoogleProblem? problem;
    var cancelled = false;
    try {
      final token = await scope.google.idToken();
      await scope.session.signInWithGoogle(token);
    } on GoogleSignInFailed catch (failure) {
      if (failure.reason == GoogleFailure.cancelled) {
        cancelled = true;
      } else {
        problem = GoogleProblem.failed;
      }
    } on DioException catch (error) {
      final failure = ApiError.from(error);
      googleWait = failure.retryAfter;
      problem = switch (failure) {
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
    if (cancelled) {
      // M-AUTH-01.google-cancelled: a neutral note, nothing else; at the top, where the frame
      // draws it, so it never covers the buttons at the bottom (UI-192).
      showToast(
        context,
        'Google sign-in was cancelled.',
        kind: ToastKind.info,
        id: '$screenId.google-cancelled',
        duration: const Duration(seconds: 4),
        placement: ToastPlacement.top,
      );
    }
  }
}
