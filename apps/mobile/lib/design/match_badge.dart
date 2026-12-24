import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// The two shapes of C-MATCH-BADGE.
enum MatchBadgeKind { pill, ring }

/// C-MATCH-BADGE: taste similarity, a whole percent 1–100 (only positive matches are shown;
/// clients show `round(score × 100)`). 60 % and up wear gold (`warning.text`: the pill's
/// outline, the ring's arc), lower ones stay neutral. The ring says MATCH under the number
/// (M-TWINS-01). Screen readers hear "87 percent match".
class MatchBadge extends StatelessWidget {
  const MatchBadge({
    super.key,
    this.id,
    required this.percent,
    this.kind = MatchBadgeKind.pill,
    this.size = 64,
  });

  /// From a recommender score (0–1): `round(score × 100)`, at least 1.
  factory MatchBadge.score(
    double score, {
    Key? key,
    String? id,
    MatchBadgeKind kind = MatchBadgeKind.pill,
  }) => MatchBadge(
    key: key,
    id: id,
    percent: (score * 100).round().clamp(1, 100),
    kind: kind,
  );

  final String? id;
  final int percent;
  final MatchBadgeKind kind;

  /// The ring's diameter (56–64).
  final double size;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final strong = percent >= 60;
    final Widget badge;
    if (kind == MatchBadgeKind.pill) {
      // As the twins and Home frames draw it: a gold outline, the number in the display face.
      final tone = strong ? colors.warningText : colors.textSecondary;
      badge = Container(
        height: 30,
        padding: const EdgeInsets.symmetric(horizontal: 10),
        decoration: BoxDecoration(
          border: Border.all(color: tone, width: 2),
          borderRadius: BorderRadius.circular(SolarisRadius.full),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: [
            Text(
              '$percent%',
              style: type.displayS.copyWith(
                fontSize: 18,
                height: 1,
                color: colors.textPrimary,
              ),
            ),
            const SizedBox(width: 3),
            Text(
              'MATCH',
              style: type.monoS.copyWith(
                fontSize: 8,
                height: 1,
                color: colors.textPrimary,
                fontWeight: FontWeight.w700,
                fontVariations: const [FontVariation('wght', 700)],
              ),
            ),
          ],
        ),
      );
    } else {
      badge = SizedBox.square(
        dimension: size,
        child: CustomPaint(
          painter: MatchRingPainter(
            value: percent / 100,
            color: strong ? colors.warningText : colors.textSecondary,
            track: colors.surface3,
          ),
          child: Center(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Text.rich(
                  TextSpan(
                    text: '$percent',
                    style: type.displayS.copyWith(
                      fontSize: size * 0.34,
                      height: 1,
                    ),
                    children: [
                      TextSpan(
                        text: '%',
                        style: type.displayS.copyWith(
                          fontSize: size * 0.2,
                          height: 1,
                        ),
                      ),
                    ],
                  ),
                ),
                SizedBox(height: size * 0.04),
                Text(
                  'MATCH',
                  style: type.monoS.copyWith(
                    fontSize: (size * 0.1).clamp(7, 11).toDouble(),
                    height: 1,
                    color: colors.textSecondary,
                    fontWeight: FontWeight.w700,
                    fontVariations: const [FontVariation('wght', 700)],
                  ),
                ),
              ],
            ),
          ),
        ),
      );
    }
    return withTestId(
      id,
      Semantics(
        label: '$percent percent match',
        excludeSemantics: true,
        child: badge,
      ),
    );
  }
}

/// The ring of [MatchBadgeKind.ring]: the [track] and the arc of [value] in [color].
class MatchRingPainter extends CustomPainter {
  const MatchRingPainter({
    required this.value,
    required this.color,
    required this.track,
  });

  final double value;
  final Color color;
  final Color track;

  @override
  void paint(Canvas canvas, Size size) {
    final stroke = size.shortestSide * 5 / 64;
    final rect = (Offset.zero & size).deflate(stroke / 2);
    canvas.drawArc(
      rect,
      0,
      math.pi * 2,
      false,
      Paint()
        ..color = track
        ..style = PaintingStyle.stroke
        ..strokeWidth = stroke,
    );
    canvas.drawArc(
      rect,
      -math.pi / 2,
      math.pi * 2 * value,
      false,
      Paint()
        ..color = color
        ..style = PaintingStyle.stroke
        ..strokeWidth = stroke,
    );
  }

  @override
  bool shouldRepaint(MatchRingPainter old) =>
      old.value != value || old.color != color || old.track != track;
}
