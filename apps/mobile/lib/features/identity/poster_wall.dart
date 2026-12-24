import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

import '../../app/app_scope.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';

/// The poster wall behind the wordmark of M-AUTH-01: tilted columns of popular films' posters that
/// drift up about 8 dp a second without an end, fading into the page towards the buttons. On
/// opening, the house lights come up (a dark layer goes from 40% to 0 in 1.2 s). Until the films
/// arrive, and when they cannot be read, the wall is made of still tiles in the theme's container
/// colours. Under reduced motion nothing drifts or dims. Decorative.
class PosterWall extends StatefulWidget {
  const PosterWall({super.key});

  @override
  State<PosterWall> createState() => _PosterWallState();
}

class _PosterWallState extends State<PosterWall> with TickerProviderStateMixin {
  static const _darkness = 0.4;
  static const _columns = 4;

  /// The posters of a column before it repeats: more than the part of the screen the wall covers.
  static const _rows = 5;

  /// How fast each column moves up, in dp a second: about 8, never in step.
  static const _speeds = [8.0, 11.0, 9.0, 12.0];

  late final AnimationController _lights = AnimationController(
    vsync: this,
    duration: const Duration(milliseconds: 1200),
  );
  late final Animation<double> _dark = _lights.drive(
    Tween(begin: _darkness, end: 0.0).chain(CurveTween(curve: Curves.easeOut)),
  );

  /// Seconds the wall has drifted; it stands still while another screen covers it.
  final _seconds = ValueNotifier(0.0);
  late final Ticker _drift = createTicker(
    (elapsed) => _seconds.value =
        elapsed.inMicroseconds / Duration.microsecondsPerSecond,
  );

  bool _asked = false;
  List<String> _posters = const [];

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (context.reduceMotion) {
      _lights.value = 1;
    } else if (_lights.isDismissed) {
      _lights.forward();
    }
    _driftIfReady();
    if (!_asked) {
      _asked = true;
      unawaited(_load());
    }
  }

  /// Without a search the API lists films by popularity.
  Future<void> _load() async {
    final api = AppScope.maybeOf(context)?.api;
    if (api == null) return;
    try {
      final page = await api.catalog.searchFilms();
      if (!mounted) return;
      setState(
        () => _posters = [
          for (final film in page.films) ?tmdbImage(film.posterPath),
        ],
      );
      _driftIfReady();
    } on Object {
      // The wall is decoration: without films it keeps its tiles.
    }
  }

  void _driftIfReady() {
    final drifts = _posters.isNotEmpty && !context.reduceMotion;
    if (drifts && !_drift.isActive) {
      unawaited(_drift.start());
    } else if (!drifts && _drift.isActive) {
      _drift.stop();
    }
  }

  @override
  void dispose() {
    _drift.dispose();
    _seconds.dispose();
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
          final posterWidth = constraints.maxWidth / 3.2;
          final posterHeight = posterWidth / SolarisSize.posterRatio;
          const gap = SolarisSpacing.s3;
          final loop = _rows * (posterHeight + gap);

          Widget poster(int column, int row) {
            final place = column * _rows + row;
            return Container(
              width: posterWidth,
              height: posterHeight,
              margin: const EdgeInsets.only(right: gap, bottom: gap),
              clipBehavior: Clip.antiAlias,
              decoration: BoxDecoration(
                borderRadius: BorderRadius.circular(SolarisRadius.s),
                gradient: LinearGradient(
                  begin: Alignment.topLeft,
                  end: Alignment.bottomRight,
                  colors: [
                    tints[(row * _columns + column + row) % tints.length],
                    colors.surface1,
                  ],
                ),
              ),
              child: _posters.isEmpty
                  ? null
                  : Image.network(
                      _posters[place % _posters.length],
                      fit: BoxFit.cover,
                      frameBuilder: fadeInImage,
                      errorBuilder: (_, _, _) => const SizedBox.shrink(),
                    ),
            );
          }

          return ClipRect(
            child: Stack(
              children: [
                Positioned(
                  left: -posterWidth * 0.55,
                  top: -posterHeight * 0.35,
                  child: Transform.rotate(
                    angle: -0.06,
                    alignment: Alignment.topLeft,
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        for (var column = 0; column < _columns; column++)
                          ValueListenableBuilder(
                            valueListenable: _seconds,
                            builder: (context, seconds, posters) =>
                                Transform.translate(
                                  offset: Offset(
                                    0,
                                    -((seconds * _speeds[column]) % loop),
                                  ),
                                  child: posters,
                                ),
                            // Drawn once; only its place changes. The second copy follows the
                            // first, so the column starts over unseen.
                            child: RepaintBoundary(
                              child: Column(
                                children: [
                                  for (var row = 0; row < 2 * _rows; row++)
                                    poster(column, row % _rows),
                                ],
                              ),
                            ),
                          ),
                      ],
                    ),
                  ),
                ),
                Positioned.fill(
                  child: FadeTransition(
                    opacity: _dark,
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
