import 'dart:ui';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// C-SPOILER-VEIL: hides spoiler text under a blur and the spoiler veil (85 %), labelled
/// "Spoiler: Aftersun". Revealing is per reader and stays for this widget's life. The hidden text
/// is not in the accessibility tree until revealed; the veil is a button
/// "Spoiler: Aftersun. Show".
class SpoilerVeil extends StatefulWidget {
  const SpoilerVeil({
    super.key,
    this.id,
    required this.child,
    this.filmTitle,
    this.revealed,
    this.onReveal,
    this.borderRadius = SolarisRadius.m,
    this.alignStart = false,
  });

  final String? id;

  /// The hidden content (usually the review or message text).
  final Widget child;

  /// The film the spoiler is about; "Spoiler · tap to reveal" without it.
  final String? filmTitle;

  /// Controlled from outside when given (a list that remembers what was revealed).
  final bool? revealed;
  final VoidCallback? onReveal;
  final double borderRadius;

  /// The label at the start (chat bubbles) instead of the centre (reviews).
  final bool alignStart;

  @override
  State<SpoilerVeil> createState() => _SpoilerVeilState();
}

class _SpoilerVeilState extends State<SpoilerVeil> {
  bool _revealed = false;

  bool get _shown => widget.revealed ?? _revealed;

  void _reveal() {
    setState(() => _revealed = true);
    widget.onReveal?.call();
  }

  @override
  Widget build(BuildContext context) {
    if (_shown) return widget.child;
    final colors = context.colors;
    final film = widget.filmTitle;
    final text = film == null ? 'Spoiler · tap to reveal' : 'Spoiler: $film';
    return withTestId(
      widget.id,
      Semantics(
        button: true,
        label: film == null ? 'Spoiler. Show' : 'Spoiler: $film. Show',
        excludeSemantics: true,
        onTap: _reveal,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: _reveal,
          child: ClipRRect(
            borderRadius: BorderRadius.circular(widget.borderRadius),
            child: Stack(
              children: [
                ImageFiltered(
                  imageFilter: ImageFilter.blur(sigmaX: 6, sigmaY: 6),
                  child: widget.child,
                ),
                Positioned.fill(
                  child: ColoredBox(
                    color: colors.spoilerVeil.withValues(alpha: 0.85),
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(
                        minHeight: SolarisSize.touchMin,
                      ),
                      child: Padding(
                        padding: const EdgeInsets.symmetric(
                          horizontal: SolarisSpacing.s3,
                        ),
                        child: Row(
                          mainAxisAlignment: widget.alignStart
                              ? MainAxisAlignment.start
                              : MainAxisAlignment.center,
                          children: [
                            Icon(
                              Symbols.visibility_off_rounded,
                              size: 20,
                              color: colors.spoilerText,
                            ),
                            const SizedBox(width: SolarisSpacing.s2),
                            Flexible(
                              child: Text(
                                text,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: context.type.labelL.copyWith(
                                  color: colors.spoilerText,
                                ),
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// The small "SPOILER" label the author sees on their own spoiler review instead of the veil
/// (M-DIARY-03.entry-detail): the veil's colours, an eye-off icon and mono caps.
class SpoilerLabel extends StatelessWidget {
  const SpoilerLabel({super.key, this.id});

  final String? id;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      id,
      Container(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
        decoration: BoxDecoration(
          color: colors.spoilerVeil,
          borderRadius: BorderRadius.circular(SolarisRadius.xs),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(
              Symbols.visibility_off_rounded,
              size: 14,
              color: colors.spoilerText,
            ),
            const SizedBox(width: 4),
            Text(
              'SPOILER',
              style: context.type.monoS.copyWith(
                color: colors.spoilerText,
                fontWeight: FontWeight.w600,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
