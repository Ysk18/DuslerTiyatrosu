import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';
import 'button.dart';
import 'ids.dart';
import 'poster_card.dart';

/// C-SHELF: a titled horizontal row of posters (Home, Profile, Film).
///
/// The head is the display title with an optional [subtitle], and "See all" ([onSeeAll]) or a
/// quiet [trailingText] on the right. States: [loading] (poster skeletons), empty (hidden, or
/// [emptyHint] where the screen wants a hint), and the row's end. [ledge] draws the shelf's
/// ledge under the posters (the design system's shelf).
///
/// A shelf is full-bleed: it draws its own 16 dp gutters so the row scrolls to the screen's
/// edge. Put it outside the screen's gutter (`SolarisScaffold(padding: SolarisScaffold.bleed)`
/// and [Gutter] around the other children).
class Shelf extends StatelessWidget {
  const Shelf({
    super.key,
    this.id,
    required this.title,
    this.subtitle,
    this.onSeeAll,
    this.seeAllLabel = 'See all',
    this.trailingText,
    this.children = const [],
    this.loading = false,
    this.emptyHint,
    this.ledge = false,
    this.skeletonSize = PosterSize.m,
    this.gap = SolarisSpacing.s3 - 2,
  });

  final String? id;
  final String title;
  final String? subtitle;
  final VoidCallback? onSeeAll;
  final String seeAllLabel;
  final String? trailingText;

  /// The posters (usually [PosterCard]s).
  final List<Widget> children;
  final bool loading;

  /// Shown instead of the row when it is empty; without it an empty shelf is hidden.
  final String? emptyHint;
  final bool ledge;
  final PosterSize skeletonSize;
  final double gap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    if (!loading && children.isEmpty && emptyHint == null) {
      return const SizedBox.shrink();
    }
    final head = Padding(
      padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.end,
        children: [
          Expanded(
            child: Semantics(
              header: true,
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  DisplayText(title, style: type.displayS),
                  if (subtitle != null)
                    Padding(
                      padding: const EdgeInsets.only(top: 2),
                      child: Text(
                        subtitle!,
                        style: type.labelM.copyWith(color: colors.textTertiary),
                      ),
                    ),
                ],
              ),
            ),
          ),
          if (onSeeAll != null)
            Button.ghost(
              id: id == null ? null : '$id.see-all',
              label: seeAllLabel,
              semanticLabel: '$seeAllLabel: $title',
              onPressed: onSeeAll,
            )
          else if (trailingText != null)
            Padding(
              padding: const EdgeInsets.only(bottom: 2),
              child: Text(
                trailingText!,
                style: type.labelM.copyWith(color: colors.textTertiary),
              ),
            ),
        ],
      ),
    );

    final Widget row;
    if (loading) {
      row = SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        physics: const NeverScrollableScrollPhysics(),
        padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
        child: Row(
          children: [
            for (var i = 0; i < 4; i++) ...[
              if (i > 0) SizedBox(width: gap),
              PosterCard.skeleton(size: skeletonSize),
            ],
          ],
        ),
      );
    } else if (children.isEmpty) {
      row = Padding(
        padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
        child: Text(
          emptyHint!,
          style: type.bodyM.copyWith(color: colors.textSecondary),
        ),
      );
    } else {
      row = SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            for (var i = 0; i < children.length; i++) ...[
              if (i > 0) SizedBox(width: gap),
              children[i],
            ],
          ],
        ),
      );
    }

    return withTestId(
      id,
      Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          head,
          const SizedBox(height: SolarisSpacing.s3),
          row,
          if (ledge && children.isNotEmpty)
            Container(
              height: 6,
              margin: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
              decoration: BoxDecoration(
                borderRadius: const BorderRadius.vertical(
                  bottom: Radius.circular(3),
                ),
                gradient: LinearGradient(
                  begin: Alignment.topCenter,
                  end: Alignment.bottomCenter,
                  colors: [colors.outlineSubtle, colors.surface2],
                ),
                boxShadow: SolarisElevation.level1,
              ),
            ),
        ],
      ),
    );
  }
}
