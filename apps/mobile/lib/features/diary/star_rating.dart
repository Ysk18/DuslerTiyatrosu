import 'package:flutter/material.dart';

import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import 'diary_format.dart';

/// Five stars that take a rating in half stars (FR-08.2): the left half of a star gives n − ½,
/// the right half n. Each half is its own button for screen readers and tests
/// (`<idPrefix>.stars-3-5`); `Clear` removes the rating when [onClear] is given.
class StarRating extends StatelessWidget {
  const StarRating({
    super.key,
    required this.idPrefix,
    required this.value,
    required this.onChanged,
    this.onClear,
    this.enabled = true,
  });

  final String idPrefix;
  final num? value;
  final ValueChanged<double> onChanged;
  final VoidCallback? onClear;
  final bool enabled;

  IconData _icon(int star) {
    final current = value ?? 0;
    if (current >= star) return Icons.star_rounded;
    if (current >= star - 0.5) return Icons.star_half_rounded;
    return Icons.star_outline_rounded;
  }

  Widget _half(BuildContext context, double stars) {
    final selected = value == stars;
    return TestId(
      '$idPrefix.${starsElement(stars)}',
      child: Semantics(
        button: true,
        selected: selected,
        enabled: enabled,
        label: '${starsNumber(stars)} stars',
        excludeSemantics: true,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: enabled ? () => onChanged(stars) : null,
          child: const SizedBox(
            width: SolarisSize.touchMin / 2,
            height: SolarisSize.touchMin,
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final color = Theme.of(context).colorScheme.primary;
    final stars = Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        for (var star = 1; star <= 5; star++)
          Stack(
            alignment: Alignment.center,
            children: [
              ExcludeSemantics(
                child: Icon(
                  _icon(star),
                  size: SolarisSize.touchMin * 0.75,
                  color: color,
                ),
              ),
              Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  _half(context, star - 0.5),
                  _half(context, star.toDouble()),
                ],
              ),
            ],
          ),
      ],
    );
    return Wrap(
      crossAxisAlignment: WrapCrossAlignment.center,
      spacing: SolarisSpacing.s2,
      children: [
        stars,
        if (onClear != null && value != null)
          TestId(
            '$idPrefix.clear',
            child: TextButton(
              onPressed: enabled ? onClear : null,
              child: const Text('Clear'),
            ),
          ),
      ],
    );
  }
}
