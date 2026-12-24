import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';
import 'motion.dart';

/// C-GOOGLE-BUTTON: Google's own dark "Continue with Google" button (Google's sign-in branding,
/// dark theme: `#131314` fill, `#8E918F` stroke, `#E3E3E3` Roboto Medium 14 text and the
/// official four-colour "G"). Google's colours are brand colours, not Solaris tokens, so they
/// live here and nowhere else. While [busy] it shows a spinner and ignores taps.
class GoogleButton extends StatelessWidget {
  const GoogleButton({
    super.key,
    required this.id,
    required this.onPressed,
    this.busy = false,
    this.label = 'Continue with Google',
  });

  /// Google's dark theme fill.
  static const fill = Color(0xFF131314);

  /// Google's dark theme stroke.
  static const stroke = Color(0xFF8E918F);

  /// Google's dark theme text.
  static const text = Color(0xFFE3E3E3);

  final String id;
  final VoidCallback? onPressed;
  final bool busy;
  final String label;

  @override
  Widget build(BuildContext context) {
    final enabled = onPressed != null && !busy;
    final radius = BorderRadius.circular(SolarisRadius.m);
    return withTestId(
      id,
      Semantics(
        button: true,
        enabled: enabled,
        label: label,
        excludeSemantics: true,
        onTap: enabled ? onPressed : null,
        child: Opacity(
          opacity: enabled || busy ? 1 : 0.55,
          child: PressScale(
            builder: (context, onPress) => Material(
              color: fill,
              shape: RoundedRectangleBorder(
                borderRadius: radius,
                side: const BorderSide(color: stroke),
              ),
              clipBehavior: Clip.antiAlias,
              child: InkWell(
                onTap: enabled ? onPressed : null,
                onHighlightChanged: onPress,
                child: ConstrainedBox(
                  constraints: const BoxConstraints(
                    minHeight: SolarisSize.touchMin,
                  ),
                  child: Padding(
                    padding: const EdgeInsets.symmetric(
                      horizontal: SolarisSpacing.s3,
                    ),
                    child: Row(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        const GoogleLogo(),
                        const SizedBox(width: SolarisSpacing.s3),
                        Flexible(
                          child: Text(
                            label,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: const TextStyle(
                              fontFamily: 'Roboto',
                              fontWeight: FontWeight.w500,
                              fontSize: 14,
                              height: 20 / 14,
                              color: text,
                            ),
                          ),
                        ),
                        if (busy) ...[
                          const SizedBox(width: SolarisSpacing.s3),
                          const SizedBox.square(
                            dimension: 16,
                            child: CircularProgressIndicator(
                              strokeWidth: 2,
                              color: text,
                            ),
                          ),
                        ],
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Google's four-colour "G" (the official mark, drawn from its 48×48 outline).
class GoogleLogo extends StatelessWidget {
  const GoogleLogo({super.key, this.size = 20});

  final double size;

  @override
  Widget build(BuildContext context) => ExcludeSemantics(
    child: CustomPaint(
      size: Size.square(size),
      painter: const _GooglePainter(),
    ),
  );
}

class _GooglePainter extends CustomPainter {
  const _GooglePainter();

  @override
  void paint(Canvas canvas, Size size) {
    canvas.scale(size.width / 48, size.height / 48);
    final red = Path()
      ..moveTo(24, 9.5)
      ..cubicTo(27.54, 9.5, 30.71, 10.72, 33.21, 13.1)
      ..lineTo(40.06, 6.25)
      ..cubicTo(35.9, 2.38, 30.47, 0, 24, 0)
      ..cubicTo(14.62, 0, 6.51, 5.38, 2.56, 13.22)
      ..lineTo(10.54, 19.41)
      ..cubicTo(12.43, 13.72, 17.74, 9.5, 24, 9.5)
      ..close();
    final blue = Path()
      ..moveTo(46.98, 24.55)
      ..cubicTo(46.98, 22.98, 46.83, 21.46, 46.6, 20)
      ..lineTo(24, 20)
      ..lineTo(24, 29.02)
      ..lineTo(36.94, 29.02)
      ..cubicTo(36.36, 31.98, 34.68, 34.5, 32.16, 36.2)
      ..lineTo(39.89, 42.2)
      ..cubicTo(44.4, 38.02, 46.98, 31.84, 46.98, 24.55)
      ..close();
    final yellow = Path()
      ..moveTo(10.53, 28.59)
      ..cubicTo(10.05, 27.14, 9.77, 25.6, 9.77, 24)
      ..cubicTo(9.77, 22.4, 10.04, 20.86, 10.53, 19.41)
      ..lineTo(2.55, 13.22)
      ..cubicTo(0.92, 16.46, 0, 20.12, 0, 24)
      ..cubicTo(0, 27.88, 0.92, 31.54, 2.56, 34.78)
      ..lineTo(10.53, 28.59)
      ..close();
    final green = Path()
      ..moveTo(24, 48)
      ..cubicTo(30.48, 48, 35.93, 45.87, 39.89, 42.19)
      ..lineTo(32.16, 36.19)
      ..cubicTo(30.01, 37.64, 27.24, 38.49, 24, 38.49)
      ..cubicTo(17.74, 38.49, 12.43, 34.27, 10.53, 28.58)
      ..lineTo(2.55, 34.77)
      ..cubicTo(6.51, 42.62, 14.62, 48, 24, 48)
      ..close();
    for (final (path, color) in [
      (red, const Color(0xFFEA4335)),
      (blue, const Color(0xFF4285F4)),
      (yellow, const Color(0xFFFBBC05)),
      (green, const Color(0xFF34A853)),
    ]) {
      canvas.drawPath(path, Paint()..color = color);
    }
  }

  @override
  bool shouldRepaint(_GooglePainter old) => false;
}
