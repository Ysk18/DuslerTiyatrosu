import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/session/session_controller.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'google.dart';

const _id = ScreenIds.welcome;

/// M-AUTH-01 Welcome: the first screen of a signed-out user (FR-01.17). A tilted wall of poster
/// frames, the SOLARIS wordmark and the tagline, then Continue with Google (when this phone can),
/// Log in with e-mail and Create account. The app has no guest browsing (#56, question 7). After
/// an account was deleted it says so once ("Your account was deleted.").
///
/// The design's "By continuing you agree to our Terms and Privacy Policy" line is left out: the
/// project has no Terms or Privacy Policy page to open yet.
class WelcomeScreen extends StatefulWidget {
  const WelcomeScreen({super.key, required this.session});

  final SessionController session;

  @override
  State<WelcomeScreen> createState() => _WelcomeScreenState();
}

class _WelcomeScreenState extends State<WelcomeScreen>
    with GoogleSignInFlow<WelcomeScreen> {
  @override
  void initState() {
    super.initState();
    if (widget.session.ended == SessionEnd.deleted) {
      widget.session.clearEnded();
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (!mounted) return;
        showToast(context, 'Your account was deleted.', kind: ToastKind.info);
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final google = AppScope.maybeOf(context)?.google.available ?? false;
    final problem = googleProblem;
    // The other ways wait while Google works (M-AUTH-01.google-loading).
    final waiting = googleBusy;
    return SolarisScaffold(
      id: _id,
      scrollable: false,
      showConnection: false,
      body: Stack(
        fit: StackFit.expand,
        children: [
          const Positioned.fill(child: _PosterWall()),
          SafeArea(
            child: LayoutBuilder(
              builder: (context, constraints) => SingleChildScrollView(
                padding: const EdgeInsets.fromLTRB(
                  SolarisSpacing.s5,
                  0,
                  SolarisSpacing.s5,
                  SolarisSpacing.s5,
                ),
                child: ConstrainedBox(
                  constraints: BoxConstraints(
                    minHeight: math.max(
                      0,
                      constraints.maxHeight - SolarisSpacing.s5,
                    ),
                  ),
                  child: Column(
                    mainAxisAlignment: MainAxisAlignment.end,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      Semantics(
                        header: true,
                        child: SolarisWordmark(
                          style: type.displayXl.copyWith(
                            fontSize: type.displayXl.fontSize! * 1.5,
                          ),
                          tracking: 0.06,
                        ),
                      ),
                      const SizedBox(height: SolarisSpacing.s2),
                      Text(
                        'Your own small cinema. Log films, find your film twin, watch together.',
                        style: type.bodyL.copyWith(color: colors.textSecondary),
                      ),
                      const SizedBox(height: SolarisSpacing.s6),
                      if (problem != null)
                        GoogleProblemNotice(
                          screenId: _id,
                          problem: problem,
                          wait: googleWait,
                        ),
                      if (google) ...[
                        GoogleButton(
                          id: '$_id.google',
                          busy: googleBusy,
                          onPressed: () => continueWithGoogle(_id),
                        ),
                        const SizedBox(height: SolarisSpacing.s3),
                      ],
                      Button.primary(
                        id: '$_id.log-in',
                        label: 'Log in with e-mail',
                        expand: true,
                        onPressed: waiting
                            ? null
                            : () => unawaited(context.push(Paths.logIn)),
                      ),
                      const SizedBox(height: SolarisSpacing.s3),
                      Button.secondary(
                        id: '$_id.create-account',
                        label: 'Create account',
                        expand: true,
                        onPressed: waiting
                            ? null
                            : () =>
                                  unawaited(context.push(Paths.createAccount)),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// The poster wall behind the wordmark: a tilted grid of empty poster frames in the theme's
/// container colours (no images), fading into the page towards the buttons. On opening, the
/// house lights come up (a dark layer goes from 40% to 0 in 1.2 s) while the wall drifts up to its
/// place, then everything is still; under reduced motion it is still from the start. Decorative.
class _PosterWall extends StatefulWidget {
  const _PosterWall();

  @override
  State<_PosterWall> createState() => _PosterWallState();
}

class _PosterWallState extends State<_PosterWall>
    with SingleTickerProviderStateMixin {
  static const _darkness = 0.4;

  /// How far under its place the wall starts: about 8 dp a second, as the design draws it.
  static const _drift = 10.0;

  late final AnimationController _lights = AnimationController(
    vsync: this,
    duration: const Duration(milliseconds: 1200),
  );
  late final Animation<double> _up = _lights.drive(
    CurveTween(curve: Curves.easeOut),
  );

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (context.reduceMotion) {
      _lights.value = 1;
    } else if (_lights.isDismissed) {
      _lights.forward();
    }
  }

  @override
  void dispose() {
    _lights.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final tints = [
      colors.dangerContainer,
      colors.verifiedContainer,
      colors.warningContainer,
      colors.accentContainer,
      colors.successContainer,
      colors.surface3,
      colors.warningContainer,
      colors.accentContainer,
      colors.verifiedContainer,
      colors.surface2,
      colors.successContainer,
      colors.dangerContainer,
    ];
    return ExcludeSemantics(
      child: LayoutBuilder(
        builder: (context, constraints) {
          final width = constraints.maxWidth;
          final posterWidth = width / 3.2;
          final posterHeight = posterWidth / SolarisSize.posterRatio;
          const gap = SolarisSpacing.s3;
          return ClipRect(
            child: Stack(
              children: [
                Positioned(
                  left: -posterWidth * 0.55,
                  top: -posterHeight * 0.35,
                  child: AnimatedBuilder(
                    animation: _up,
                    builder: (context, wall) => Transform.translate(
                      offset: Offset(0, _drift * (1 - _up.value)),
                      child: wall,
                    ),
                    child: Transform.rotate(
                      angle: -0.06,
                      alignment: Alignment.topLeft,
                      child: Column(
                        children: [
                          for (var row = 0; row < 4; row++)
                            Padding(
                              padding: const EdgeInsets.only(bottom: gap),
                              child: Row(
                                children: [
                                  for (var col = 0; col < 4; col++)
                                    Container(
                                      width: posterWidth,
                                      height: posterHeight,
                                      margin: const EdgeInsets.only(right: gap),
                                      decoration: BoxDecoration(
                                        borderRadius: BorderRadius.circular(
                                          SolarisRadius.s,
                                        ),
                                        gradient: LinearGradient(
                                          begin: Alignment.topLeft,
                                          end: Alignment.bottomRight,
                                          colors: [
                                            tints[(row * 4 + col + row) %
                                                tints.length],
                                            colors.surface1,
                                          ],
                                        ),
                                      ),
                                    ),
                                ],
                              ),
                            ),
                        ],
                      ),
                    ),
                  ),
                ),
                Positioned.fill(
                  child: FadeTransition(
                    opacity: _up.drive(Tween(begin: _darkness, end: 0)),
                    child: ColoredBox(color: colors.surface0),
                  ),
                ),
                // The wall fades into the page under the wordmark.
                Positioned.fill(
                  child: DecoratedBox(
                    decoration: BoxDecoration(
                      gradient: LinearGradient(
                        begin: Alignment.topCenter,
                        end: Alignment.bottomCenter,
                        stops: const [0, 0.3, 0.55],
                        colors: [
                          colors.surface0.withValues(alpha: 0.15),
                          colors.surface0.withValues(alpha: 0.45),
                          colors.surface0,
                        ],
                      ),
                    ),
                  ),
                ),
              ],
            ),
          );
        },
      ),
    );
  }
}
