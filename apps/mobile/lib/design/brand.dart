import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';

/// The Solaris mark (design "App identity"): a solar disc rising behind two film-strip lines,
/// built from circles and bars only so it scales from the launcher icon to the splash.
class SolarisLogo extends StatelessWidget {
  const SolarisLogo({super.key, this.size = 96, this.ring = false});

  final double size;

  /// The splash's ring around the disc (6 dp at 96 dp, `accent.container`).
  final bool ring;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return Semantics(
      label: 'Solaris',
      image: true,
      child: SizedBox.square(
        dimension: size,
        child: CustomPaint(
          painter: SolarisLogoPainter(
            disc: colors.accentFill,
            sun: colors.accentOnFill,
            strip: colors.surface0,
            ring: ring ? colors.accentContainer : null,
          ),
        ),
      ),
    );
  }
}

/// Paints the mark into its square; also used to render the launcher icon and splash images.
class SolarisLogoPainter extends CustomPainter {
  const SolarisLogoPainter({
    required this.disc,
    required this.sun,
    required this.strip,
    this.ring,
    this.cutOut = false,
  });

  final Color disc;
  final Color sun;
  final Color strip;
  final Color? ring;

  /// The sun and the strips are holes instead of colours (the one-colour themed icon).
  final bool cutOut;

  @override
  void paint(Canvas canvas, Size size) {
    final d = size.shortestSide;
    final rect = Offset.zero & Size.square(d);
    final ringColor = ring;
    if (cutOut) canvas.saveLayer(rect.inflate(d), Paint());
    Paint fill(Color color) => cutOut && color != disc
        ? (Paint()..blendMode = BlendMode.clear)
        : (Paint()..color = color);
    if (ringColor != null) {
      canvas.drawCircle(
        rect.center,
        d / 2 + d * 6 / 96,
        Paint()..color = ringColor,
      );
    }
    canvas.save();
    canvas.clipPath(Path()..addOval(rect));
    canvas.drawRect(rect, Paint()..color = disc);
    // The sun: 38 of 96, its top-left corner at 18 of 96.
    final sunSize = d * 38 / 96;
    canvas.drawOval(
      Rect.fromLTWH(d * 18 / 96, d * 18 / 96, sunSize, sunSize),
      fill(sun),
    );
    canvas.restore();
    // Two strips: 4 of 96 high at 36 from the bottom, 6 of 96 high at 22 from the bottom. They
    // cut through the ring too, as on the splash.
    final outer = ringColor == null
        ? rect
        : Rect.fromCircle(center: rect.center, radius: d / 2 + d * 6 / 96);
    canvas.save();
    canvas.clipPath(Path()..addOval(outer));
    final paint = fill(strip);
    canvas.drawRect(
      Rect.fromLTWH(
        outer.left,
        d - d * 36 / 96 - d * 4 / 96,
        outer.width,
        d * 4 / 96,
      ),
      paint,
    );
    canvas.drawRect(
      Rect.fromLTWH(
        outer.left,
        d - d * 22 / 96 - d * 6 / 96,
        outer.width,
        d * 6 / 96,
      ),
      paint,
    );
    canvas.restore();
    if (cutOut) canvas.restore();
  }

  @override
  bool shouldRepaint(SolarisLogoPainter old) =>
      old.disc != disc ||
      old.sun != sun ||
      old.strip != strip ||
      old.ring != ring ||
      old.cutOut != cutOut;
}

/// The wordmark "SOLARIS": Big Shoulders Display 900, wide tracking. [style] picks the size
/// (`context.type.displayM` in the app bar of the tab roots, `displayXl` on the splash).
class SolarisWordmark extends StatelessWidget {
  const SolarisWordmark({super.key, this.style, this.tracking = 0.08});

  final TextStyle? style;

  /// Letter spacing in em: 0.08 in app bars, 0.14 on the splash.
  final double tracking;

  @override
  Widget build(BuildContext context) {
    final base = style ?? context.type.displayM;
    final size = base.fontSize ?? SolarisText.displayM.fontSize!;
    return Text(
      'SOLARIS',
      semanticsLabel: 'Solaris',
      style: base.copyWith(
        fontWeight: FontWeight.w900,
        fontVariations: const [FontVariation('wght', 900)],
        letterSpacing: size * tracking,
        height: 1,
      ),
    );
  }
}
