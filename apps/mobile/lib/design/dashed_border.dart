import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';

/// The line of a [DashedBorder].
enum DashStyle {
  /// Round 1.5 dp dots (Coming soon's date badges and month headers, M-SOON-01).
  dotted(1.5, 3.5),

  /// 5 dp dashes ("Request sent" on C-RELATION-BUTTON).
  dashed(5, 4);

  const DashStyle(this.dash, this.gap);

  final double dash;
  final double gap;
}

/// A dotted or dashed outline drawn over [child] (Flutter's `Border` has only solid lines): the
/// marquee date badges and month headers of Coming soon, a pending request. [color] defaults to
/// `outline.strong`; [radius] follows the child's corners.
class DashedBorder extends StatelessWidget {
  const DashedBorder({
    super.key,
    required this.child,
    this.style = DashStyle.dashed,
    this.color,
    this.radius = SolarisRadius.m,
    this.strokeWidth = 1.5,
  });

  final Widget child;
  final DashStyle style;
  final Color? color;
  final double radius;
  final double strokeWidth;

  @override
  Widget build(BuildContext context) => CustomPaint(
    foregroundPainter: _DashPainter(
      color: color ?? context.colors.outlineStrong,
      style: style,
      radius: radius,
      strokeWidth: strokeWidth,
    ),
    child: child,
  );
}

class _DashPainter extends CustomPainter {
  const _DashPainter({
    required this.color,
    required this.style,
    required this.radius,
    required this.strokeWidth,
  });

  final Color color;
  final DashStyle style;
  final double radius;
  final double strokeWidth;

  @override
  void paint(Canvas canvas, Size size) {
    final rect = RRect.fromRectAndRadius(
      (Offset.zero & size).deflate(strokeWidth / 2),
      Radius.circular(radius),
    );
    final path = Path()..addRRect(rect);
    final paint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = strokeWidth
      ..strokeCap = style == DashStyle.dotted
          ? StrokeCap.round
          : StrokeCap.butt;
    // A dot is a zero-length dash with round caps.
    final dash = style == DashStyle.dotted ? 0.01 : style.dash;
    final step = style.dash + style.gap;
    for (final metric in path.computeMetrics()) {
      for (var d = 0.0; d < metric.length; d += step) {
        canvas.drawPath(metric.extractPath(d, d + dash), paint);
      }
    }
  }

  @override
  bool shouldRepaint(_DashPainter old) =>
      old.color != color ||
      old.style != style ||
      old.radius != radius ||
      old.strokeWidth != strokeWidth;
}
