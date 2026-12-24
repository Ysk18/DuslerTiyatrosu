import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';
import 'links.dart';
import 'motion.dart';

/// C-SWIPE-CARD: one Movie Night candidate. The Yes and No buttons are always visible; dragging
/// the card sideways is the optional shortcut (right Yes, left No) and shows the stamp. [vote]
/// shows a vote already given. The title opens the film page.
class SwipeCard extends StatefulWidget {
  const SwipeCard({
    super.key,
    this.id,
    required this.filmId,
    required this.title,
    this.posterUrl,
    this.meta,
    this.addedBy,
    required this.onYes,
    required this.onNo,
    this.vote,
  });

  /// The test id; the buttons are `<id>.yes` and `<id>.no`.
  final String? id;
  final int filmId;
  final String title;
  final String? posterUrl;

  /// "2014 · 196 MIN · NURI BILGE CEYLAN".
  final String? meta;

  /// "Added by @ecewatches · on MUBI in Turkey".
  final String? addedBy;

  /// `null` disables voting (sending, or voting closed).
  final VoidCallback? onYes;
  final VoidCallback? onNo;

  /// The vote already given: `true` yes, `false` no.
  final bool? vote;

  @override
  State<SwipeCard> createState() => _SwipeCardState();
}

class _SwipeCardState extends State<SwipeCard> {
  double _dx = 0;

  void _end(double width) {
    final threshold = width * 0.28;
    if (_dx > threshold && widget.onYes != null) {
      widget.onYes!();
    } else if (_dx < -threshold && widget.onNo != null) {
      widget.onNo!();
    }
    setState(() => _dx = 0);
  }

  String? _sub(String part) => widget.id == null ? null : '${widget.id}.$part';

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final enabled = widget.onYes != null && widget.onNo != null;
    final stamp = _dx > 24 || widget.vote == true
        ? ('YES', colors.successText)
        : _dx < -24 || widget.vote == false
        ? ('NO', colors.dangerText)
        : null;
    final placeholder = ColoredBox(color: colors.surface3);
    return withTestId(
      widget.id,
      LayoutBuilder(
        builder: (context, constraints) {
          final card = AspectRatio(
            aspectRatio: SolarisSize.posterRatio,
            child: ClipRRect(
              borderRadius: BorderRadius.circular(SolarisRadius.l),
              child: Stack(
                fit: StackFit.expand,
                children: [
                  if (widget.posterUrl == null)
                    placeholder
                  else
                    Image.network(
                      widget.posterUrl!,
                      fit: BoxFit.cover,
                      errorBuilder: (_, _, _) => placeholder,
                      frameBuilder: fadeInImage,
                    ),
                  Positioned(
                    left: 0,
                    right: 0,
                    bottom: 0,
                    child: DecoratedBox(
                      decoration: BoxDecoration(gradient: colors.scrimPoster),
                      child: Padding(
                        padding: const EdgeInsets.fromLTRB(
                          SolarisSpacing.s4,
                          SolarisSpacing.s10,
                          SolarisSpacing.s4,
                          SolarisSpacing.s4,
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            FilmLink(
                              filmId: widget.filmId,
                              title: widget.title,
                              child: Text(
                                widget.title.toUpperCase(),
                                maxLines: 2,
                                overflow: TextOverflow.ellipsis,
                                style: type.displayL.copyWith(
                                  color: colors.accentOnFill,
                                ),
                              ),
                            ),
                            if (widget.meta != null)
                              Text(
                                widget.meta!.toUpperCase(),
                                style: type.monoS.copyWith(
                                  color: colors.accentOnFill,
                                ),
                              ),
                            if (widget.addedBy != null)
                              Text(
                                widget.addedBy!,
                                style: type.bodyM.copyWith(
                                  color: colors.textSecondary,
                                ),
                              ),
                          ],
                        ),
                      ),
                    ),
                  ),
                  if (stamp != null)
                    Positioned(
                      top: SolarisSpacing.s5,
                      left: stamp.$1 == 'YES' ? SolarisSpacing.s5 : null,
                      right: stamp.$1 == 'NO' ? SolarisSpacing.s5 : null,
                      child: ExcludeSemantics(
                        child: Transform.rotate(
                          angle: stamp.$1 == 'YES' ? -0.2 : 0.2,
                          child: Container(
                            padding: const EdgeInsets.symmetric(
                              horizontal: SolarisSpacing.s2,
                            ),
                            decoration: BoxDecoration(
                              border: Border.all(color: stamp.$2, width: 3),
                              borderRadius: BorderRadius.circular(
                                SolarisRadius.s,
                              ),
                            ),
                            child: Text(
                              stamp.$1,
                              style: type.displayM.copyWith(color: stamp.$2),
                            ),
                          ),
                        ),
                      ),
                    ),
                ],
              ),
            ),
          );
          return Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Flexible(
                child: GestureDetector(
                  onHorizontalDragUpdate: enabled
                      ? (details) => setState(() => _dx += details.delta.dx)
                      : null,
                  onHorizontalDragEnd: enabled
                      ? (_) => _end(constraints.maxWidth)
                      : null,
                  child: Transform.translate(
                    offset: Offset(_dx, 0),
                    child: Transform.rotate(angle: _dx / 1200, child: card),
                  ),
                ),
              ),
              const SizedBox(height: SolarisSpacing.s4),
              Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  _VoteButton(
                    id: _sub('no'),
                    label: 'No to ${widget.title}',
                    icon: Symbols.close_rounded,
                    color: colors.dangerText,
                    filled: false,
                    selected: widget.vote == false,
                    onPressed: widget.onNo,
                  ),
                  const SizedBox(width: SolarisSpacing.s6),
                  _VoteButton(
                    id: _sub('yes'),
                    label: 'Yes to ${widget.title}',
                    icon: Symbols.check_rounded,
                    color: colors.accentOnFill,
                    filled: true,
                    selected: widget.vote == true,
                    onPressed: widget.onYes,
                  ),
                ],
              ),
            ],
          );
        },
      ),
    );
  }
}

class _VoteButton extends StatelessWidget {
  const _VoteButton({
    required this.id,
    required this.label,
    required this.icon,
    required this.color,
    required this.filled,
    required this.selected,
    required this.onPressed,
  });

  final String? id;
  final String label;
  final IconData icon;
  final Color color;
  final bool filled;
  final bool selected;
  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      id,
      Semantics(
        button: true,
        selected: selected,
        enabled: onPressed != null,
        label: label,
        excludeSemantics: true,
        onTap: onPressed,
        child: GestureDetector(
          onTap: onPressed,
          child: Opacity(
            opacity: onPressed == null ? 0.5 : 1,
            child: Container(
              width: 64,
              height: 64,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                color: filled ? colors.accentFill : Colors.transparent,
                border: Border.all(
                  color: filled ? colors.successText : colors.dangerText,
                  width: selected ? 3 : 1.5,
                ),
              ),
              child: Icon(icon, size: 28, color: color),
            ),
          ),
        ),
      ),
    );
  }
}
