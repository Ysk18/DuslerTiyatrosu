import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';
import 'links.dart';
import 'rating_input.dart';
import 'spoiler_veil.dart';
import 'user_chip.dart';

/// C-REVIEW-CARD: a review in a list (Film, Profile, Diary).
///
/// The author is a link to their cinema. Variants: default, long (clamped to [clampLines] with
/// "Read more"), spoiler (veiled until the reader reveals it), mine ([onEdit] / [onDelete] in
/// its ⋯), others ([menu]: put the `SafetyMenuButton` with Report and Block there).
class ReviewCard extends StatefulWidget {
  const ReviewCard({
    super.key,
    this.id,
    required this.username,
    this.displayName,
    this.avatar,
    this.verified = false,
    this.rating,
    required this.text,
    this.spoiler = false,
    this.filmTitle,
    this.time,
    this.meta,
    this.menu,
    this.onEdit,
    this.onDelete,
    this.clampLines = 4,
  });

  final String? id;
  final String username;
  final String? displayName;

  /// The author's avatar with their photo, [avatarSize] wide; the initials without it.
  final Widget? avatar;
  final bool verified;
  final double? rating;
  final String text;
  final bool spoiler;
  final String? filmTitle;

  /// "3 days ago".
  final String? time;

  /// Extra quiet details before the time ("12 likes").
  final String? meta;

  /// The ⋯ of someone else's review (Report, Block).
  final Widget? menu;

  /// My own review: Edit and Delete.
  final VoidCallback? onEdit;
  final VoidCallback? onDelete;
  final int clampLines;

  static const double avatarSize = 28;

  @override
  State<ReviewCard> createState() => _ReviewCardState();
}

class _ReviewCardState extends State<ReviewCard> {
  bool _expanded = false;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final name = widget.displayName ?? widget.username;
    final mine = widget.onEdit != null || widget.onDelete != null;
    final style = type.bodyM;

    final body = LayoutBuilder(
      builder: (context, constraints) {
        final painter = TextPainter(
          text: TextSpan(text: widget.text, style: style),
          maxLines: widget.clampLines,
          textDirection: Directionality.of(context),
          textScaler: MediaQuery.textScalerOf(context),
        )..layout(maxWidth: constraints.maxWidth);
        final long = painter.didExceedMaxLines;
        return Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(
              widget.text,
              style: style,
              maxLines: _expanded ? null : widget.clampLines,
              overflow: _expanded ? null : TextOverflow.ellipsis,
            ),
            if (long && !_expanded)
              withTestId(
                widget.id == null ? null : '${widget.id}.read-more',
                TextButton(
                  style: TextButton.styleFrom(
                    padding: EdgeInsets.zero,
                    alignment: Alignment.centerLeft,
                  ),
                  onPressed: () => setState(() => _expanded = true),
                  child: const Text('Read more'),
                ),
              ),
          ],
        );
      },
    );

    final rating = widget.rating;
    final card = Container(
      padding: const EdgeInsets.all(SolarisSpacing.s4),
      decoration: BoxDecoration(
        color: colors.surface2,
        borderRadius: BorderRadius.circular(SolarisRadius.m),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          Row(
            children: [
              Expanded(
                child: Align(
                  alignment: Alignment.centerLeft,
                  child: UserLink(
                    username: widget.username,
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(
                        minHeight: SolarisSize.touchMin - 8,
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          widget.avatar ??
                              Avatar(
                                name: name,
                                username: widget.username,
                                size: ReviewCard.avatarSize,
                              ),
                          const SizedBox(width: SolarisSpacing.s2),
                          Flexible(
                            child: Text(
                              name,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: type.labelL,
                            ),
                          ),
                          if (widget.verified) ...[
                            const SizedBox(width: SolarisSpacing.s1),
                            Icon(
                              Symbols.verified_rounded,
                              size: 16,
                              fill: 1,
                              color: colors.verifiedTick,
                              semanticLabel: 'Verified',
                            ),
                          ],
                        ],
                      ),
                    ),
                  ),
                ),
              ),
              if (rating != null) RatingStars(value: rating),
              if (mine)
                PopupMenuButton<VoidCallback>(
                  key: widget.id == null ? null : ValueKey('${widget.id}.mine'),
                  tooltip: 'More options',
                  icon: Icon(
                    Symbols.more_horiz_rounded,
                    color: colors.textSecondary,
                  ),
                  onSelected: (action) => action(),
                  itemBuilder: (_) => [
                    if (widget.onEdit != null)
                      PopupMenuItem(
                        value: widget.onEdit,
                        child: const Text('Edit'),
                      ),
                    if (widget.onDelete != null)
                      PopupMenuItem(
                        value: widget.onDelete,
                        child: Text(
                          'Delete',
                          style: type.bodyL.copyWith(color: colors.dangerText),
                        ),
                      ),
                  ],
                )
              else if (widget.menu != null)
                widget.menu!,
            ],
          ),
          const SizedBox(height: SolarisSpacing.s2),
          if (widget.spoiler)
            SpoilerVeil(
              id: widget.id == null ? null : '${widget.id}.show-spoiler',
              filmTitle: widget.filmTitle,
              child: body,
            )
          else
            body,
          if (widget.time != null || widget.meta != null) ...[
            const SizedBox(height: SolarisSpacing.s2),
            Row(
              children: [
                if (widget.meta != null) ...[
                  Text(
                    widget.meta!,
                    style: type.labelM.copyWith(color: colors.textTertiary),
                  ),
                  const SizedBox(width: SolarisSpacing.s4),
                ],
                if (widget.time != null)
                  Text(
                    widget.time!,
                    style: type.labelM.copyWith(color: colors.textTertiary),
                  ),
              ],
            ),
          ],
        ],
      ),
    );
    return withTestId(widget.id, card);
  }
}
