import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// The sizes of C-RATING-INPUT.
enum RatingInputSize {
  /// The film page's row: 32 dp stars in 48 dp targets.
  inline(32, SolarisSize.touchMin),

  /// The log sheet: 40 dp stars.
  large(40, 56),

  /// Quick rate on Film twins: 24 dp stars, still 48 dp targets.
  quick(24, SolarisSize.touchMin);

  const RatingInputSize(this.star, this.target);

  final double star;
  final double target;
}

/// "4.5" or "4".
String ratingText(double value) =>
    value == value.roundToDouble() ? value.toStringAsFixed(0) : '$value';

/// C-RATING-INPUT: 0.5–5 stars. Tapping anywhere on a star gives it whole; tapping the same star
/// again gives the half; dragging across the stars scrubs in half stars (M-DIARY-01.rated-4-5,
/// RR-022): the stars follow the finger, and [onChanged] hears only where it was lifted. Screen readers get one adjustable slider ("Rating, 3.5 of 5") that moves by half a
/// star.
///
/// Test ids: each star `<id>.star-<n>`.
class RatingInput extends StatefulWidget {
  const RatingInput({
    super.key,
    this.id,
    required this.value,
    required this.onChanged,
    this.size = RatingInputSize.inline,
    this.showValue = true,
    this.label = 'Rating',
  });

  /// The test id; each star is `<id>.star-<n>`.
  final String? id;

  /// 0.5–5, or `null` for not rated.
  final double? value;

  /// `null` makes it read only.
  final ValueChanged<double>? onChanged;
  final RatingInputSize size;

  /// The number after the stars ("3.5").
  final bool showValue;
  final String label;

  @override
  State<RatingInput> createState() => _RatingInputState();
}

class _RatingInputState extends State<RatingInput> {
  /// The half star under the finger while it drags.
  double? _dragged;

  void _tap(int star) {
    final current = widget.value;
    widget.onChanged?.call(
      current == star.toDouble() ? star - 0.5 : star.toDouble(),
    );
  }

  /// A drag at [dx] (from the left of the first star) gives the half star under it.
  void _scrub(double dx) {
    final next = ((dx / widget.size.target) * 2).ceil().clamp(1, 10) / 2;
    if (next != _dragged) setState(() => _dragged = next);
  }

  void _drop({required bool save}) {
    final next = _dragged;
    setState(() => _dragged = null);
    if (save && next != null && next != widget.value) {
      widget.onChanged?.call(next);
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final RatingInput(:id, :size, :showValue, :label, :onChanged) = widget;
    final value = _dragged ?? widget.value;
    final current = value ?? 0;
    final enabled = onChanged != null;
    final stars = <Widget>[
      for (var star = 1; star <= 5; star++)
        withTestId(
          id == null ? null : '$id.star-$star',
          Semantics(
            button: true,
            label: '$star stars',
            child: GestureDetector(
              behavior: HitTestBehavior.opaque,
              onTap: enabled ? () => _tap(star) : null,
              child: SizedBox.square(
                dimension: size.target,
                child: Center(
                  child: Icon(
                    current >= star
                        ? Symbols.star_rounded
                        : current >= star - 0.5
                        ? Symbols.star_half_rounded
                        : Symbols.star_rounded,
                    size: size.star,
                    fill: current >= star - 0.5 ? 1 : 0,
                    color: current >= star - 0.5
                        ? colors.accentText
                        : colors.textTertiary,
                  ),
                ),
              ),
            ),
          ),
        ),
    ];
    final spoken = value == null ? 'not rated' : '${ratingText(current)} of 5';
    return withTestId(
      id,
      Semantics(
        slider: true,
        label: label,
        value: spoken,
        increasedValue: current >= 5
            ? null
            : '${ratingText(current + 0.5)} of 5',
        decreasedValue: current <= 0.5
            ? null
            : '${ratingText(current - 0.5)} of 5',
        onIncrease: enabled && current < 5
            ? () => onChanged(current + 0.5)
            : null,
        onDecrease: enabled && current > 0.5
            ? () => onChanged(current - 0.5)
            : null,
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            // The stars stay in the semantics tree (as buttons inside the slider) so device
            // tools (Appium) find `<id>.star-N`.
            GestureDetector(
              onHorizontalDragStart: enabled
                  ? (details) => _scrub(details.localPosition.dx)
                  : null,
              onHorizontalDragUpdate: enabled
                  ? (details) => _scrub(details.localPosition.dx)
                  : null,
              onHorizontalDragEnd: enabled ? (_) => _drop(save: true) : null,
              onHorizontalDragCancel: enabled ? () => _drop(save: false) : null,
              child: Row(mainAxisSize: MainAxisSize.min, children: stars),
            ),
            if (showValue && value != null) ...[
              const SizedBox(width: SolarisSpacing.s3),
              ExcludeSemantics(
                child: Text(ratingText(current), style: context.type.displayM),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// A rating shown, not changed: small filled stars ("★★★★½") in `accent.text`.
class RatingStars extends StatelessWidget {
  const RatingStars({super.key, required this.value, this.size = 16});

  final double value;
  final double size;

  @override
  Widget build(BuildContext context) {
    final color = context.colors.accentText;
    return Semantics(
      label: '${ratingText(value)} stars',
      excludeSemantics: true,
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          for (var star = 1; star <= 5; star++)
            if (value >= star - 0.5)
              Icon(
                value >= star
                    ? Symbols.star_rounded
                    : Symbols.star_half_rounded,
                size: size,
                fill: 1,
                color: color,
              ),
        ],
      ),
    );
  }
}
