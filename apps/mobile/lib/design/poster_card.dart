import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'dashed_border.dart';
import 'ids.dart';
import 'links.dart';
import 'motion.dart';
import 'skeleton.dart';

/// The sizes of C-POSTER-CARD: S 72×108, M 104×156, L 140×210, or [grid] (fills its column).
/// Always 2:3, never cropped.
enum PosterSize {
  s(SolarisSize.posterSWidth),
  m(SolarisSize.posterMWidth),
  l(SolarisSize.posterLWidth),
  grid(null);

  const PosterSize(this.width);

  final double? width;
}

/// C-POSTER-CARD: a film poster that is always a [FilmLink] to the film page.
///
/// States: [watched] (check badge), [myRating] (stars on the scrim), [onWatchlist] (bookmark),
/// no poster (striped placeholder with the title), loading ([PosterCard.skeleton]). Text on a
/// poster sits on the poster scrim only. [caption] puts the title (and [captionDetail]) under
/// the poster, as the Home shelves do; otherwise the title is on the poster's scrim when
/// [titleOnPoster]. Screen readers hear "Past Lives, 2023, watched, rated 4.5".
class PosterCard extends StatelessWidget {
  const PosterCard({
    super.key,
    this.id,
    required this.filmId,
    required this.title,
    this.year,
    this.posterUrl,
    this.size = PosterSize.m,
    this.watched = false,
    this.myRating,
    this.onWatchlist = false,
    this.overlayLabel,
    this.caption = false,
    this.captionLines = 2,
    this.captionDetail,
    this.captionDetailColor,
    this.dateTag,
    this.titleOnPoster = false,
    this.onLongPress,
  });

  final String? id;

  /// The TMDB film id.
  final int filmId;
  final String title;
  final int? year;

  /// The full poster image address; `null` shows the striped placeholder.
  final String? posterUrl;
  final PosterSize size;
  final bool watched;

  /// The viewer's rating, 0.5–5.
  final double? myRating;
  final bool onWatchlist;

  /// A short mono line on the scrim ("FOR YOU 4.6★").
  final String? overlayLabel;

  /// The title under the poster.
  final bool caption;

  /// The most lines the caption takes; a grid with actions under each tile uses 1, so the
  /// actions line up across a row (M-DIARY-05, RR-077).
  final int captionLines;

  /// A second mono line under the caption ("FROM YOUR WATCHLIST").
  final String? captionDetail;

  /// The colour of [captionDetail]; `accent.text` when not given (a year is `text.secondary`).
  final Color? captionDetailColor;

  /// A date tile above the poster ("20 NOV", the Coming Soon shelf).
  final String? dateTag;
  final bool titleOnPoster;

  /// The long-press menu (log, watchlist, add to list).
  final VoidCallback? onLongPress;

  /// A poster while it loads.
  static Widget skeleton({PosterSize size = PosterSize.m, String? id}) =>
      _PosterSkeleton(size: size, id: id);

  String get _label => [
    title,
    if (year != null) '$year',
    if (watched) 'watched',
    if (myRating != null) 'rated ${_rating(myRating!)}',
    if (onWatchlist) 'on your watchlist',
    ?dateTag,
  ].join(', ');

  static String _rating(double value) =>
      value == value.roundToDouble() ? value.toStringAsFixed(0) : '$value';

  @override
  Widget build(BuildContext context) {
    final width = size.width;
    final poster = _Poster(card: this);
    Widget body;
    if (caption || dateTag != null) {
      final type = context.type;
      final colors = context.colors;
      body = Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (dateTag != null) ...[
            PosterDateTag(text: dateTag!),
            const SizedBox(height: SolarisSpacing.s2),
          ],
          poster,
          if (caption) ...[
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              title,
              maxLines: captionLines,
              overflow: TextOverflow.ellipsis,
              style: type.labelL,
            ),
            if (captionDetail != null)
              _MonoLine(
                text: captionDetail!,
                color: captionDetailColor ?? colors.accentText,
              ),
          ],
        ],
      );
    } else {
      body = poster;
    }
    if (width != null) body = SizedBox(width: width, child: body);
    return FilmLink(
      id: id,
      filmId: filmId,
      title: title,
      label: _label,
      onLongPress: onLongPress,
      child: body,
    );
  }
}

class _Poster extends StatelessWidget {
  const _Poster({required this.card});

  final PosterCard card;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final small = card.size == PosterSize.s;
    final url = card.posterUrl;
    const placeholder = _Placeholder();
    final rating = card.myRating;
    // Without a poster the title goes on the scrim, as the design's striped placeholders do.
    final titleOnScrim = card.titleOnPoster || (url == null && !card.caption);
    final hasScrim =
        card.overlayLabel != null || rating != null || titleOnScrim;
    return AspectRatio(
      aspectRatio: SolarisSize.posterRatio,
      child: DecoratedBox(
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(SolarisRadius.poster),
          boxShadow: SolarisElevation.level1,
        ),
        position: DecorationPosition.background,
        child: ClipRRect(
          borderRadius: BorderRadius.circular(SolarisRadius.poster),
          child: Stack(
            fit: StackFit.expand,
            children: [
              if (url == null)
                placeholder
              else ...[
                ColoredBox(color: colors.surface2),
                Image.network(
                  url,
                  fit: BoxFit.cover,
                  errorBuilder: (_, _, _) => placeholder,
                  frameBuilder: fadeInImage,
                ),
              ],
              if (hasScrim)
                Positioned(
                  left: 0,
                  right: 0,
                  bottom: 0,
                  child: DecoratedBox(
                    decoration: BoxDecoration(gradient: colors.scrimPoster),
                    child: Padding(
                      padding: EdgeInsets.fromLTRB(
                        small ? 6 : 8,
                        small ? 16 : 24,
                        small ? 6 : 8,
                        small ? 6 : 8,
                      ),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          if (titleOnScrim)
                            Text(
                              card.title.toUpperCase(),
                              semanticsLabel: card.title,
                              maxLines: 2,
                              overflow: TextOverflow.ellipsis,
                              style: _posterTitle(type, card.size),
                            ),
                          if (card.overlayLabel != null)
                            _MonoLine(
                              text: card.overlayLabel!,
                              color: colors.accentOnFill,
                              star: colors.accentOnFill,
                            ),
                          if (rating != null)
                            Row(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                Icon(
                                  Symbols.star_rounded,
                                  size: 13,
                                  fill: 1,
                                  color: colors.accentText,
                                ),
                                const SizedBox(width: 2),
                                Text(
                                  PosterCard._rating(rating),
                                  style: type.monoS.copyWith(
                                    color: colors.accentOnFill,
                                  ),
                                ),
                              ],
                            ),
                        ],
                      ),
                    ),
                  ),
                ),
              if (card.watched || card.onWatchlist)
                Positioned(
                  top: 6,
                  right: 6,
                  child: Row(
                    children: [
                      if (card.onWatchlist)
                        _Badge(
                          icon: Symbols.bookmark_rounded,
                          color: colors.accentOnFill,
                          background: colors.accentFill,
                          small: small,
                        ),
                      if (card.onWatchlist && card.watched)
                        const SizedBox(width: 4),
                      if (card.watched)
                        _Badge(
                          icon: Symbols.check_rounded,
                          color: colors.successText,
                          background: colors.surface0.withValues(alpha: 0.82),
                          small: small,
                        ),
                    ],
                  ),
                ),
              // The poster's hairline edge.
              DecoratedBox(
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(SolarisRadius.poster),
                  border: Border.all(
                    color: colors.textPrimary.withValues(alpha: 0.08),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

TextStyle _posterTitle(SolarisType type, PosterSize size) {
  final fontSize = switch (size) {
    PosterSize.s => 12.0,
    PosterSize.m => 15.0,
    PosterSize.l || PosterSize.grid => 20.0,
  };
  return type.displayS.copyWith(
    fontSize: fontSize,
    height: 0.95,
    letterSpacing: 0,
  );
}

/// A small mono line on or under a poster ("FOR YOU 4.6★", "FROM YOUR WATCHLIST"). A ★ is
/// drawn as the star icon, so it never depends on the font having the glyph.
class _MonoLine extends StatelessWidget {
  const _MonoLine({required this.text, required this.color, this.star});

  final String text;
  final Color color;
  final Color? star;

  @override
  Widget build(BuildContext context) {
    final style = context.type.monoS.copyWith(
      color: color,
      fontSize: 10,
      letterSpacing: 0.6,
    );
    final parts = text.toUpperCase().split('★');
    return Text.rich(
      TextSpan(
        children: [
          for (var i = 0; i < parts.length; i++) ...[
            if (i > 0)
              WidgetSpan(
                alignment: PlaceholderAlignment.middle,
                child: Icon(
                  Symbols.star_rounded,
                  size: 11,
                  fill: 1,
                  color: star ?? color,
                ),
              ),
            TextSpan(text: parts[i]),
          ],
        ],
      ),
      semanticsLabel: text,
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
      style: style,
    );
  }
}

class _Badge extends StatelessWidget {
  const _Badge({
    required this.icon,
    required this.color,
    required this.background,
    required this.small,
  });

  final IconData icon;
  final Color color;
  final Color background;
  final bool small;

  @override
  Widget build(BuildContext context) => Container(
    width: small ? 20 : 28,
    height: small ? 20 : 28,
    decoration: BoxDecoration(color: background, shape: BoxShape.circle),
    child: Icon(icon, size: small ? 14 : 18, fill: 1, color: color),
  );
}

/// No poster: diagonal stripes on `surface.2`; the title is on the scrim.
/// C-POSTER-CARD's image without the link: the thumbnails of a list's collage, of a picker row
/// and of a row whose whole surface is already the link. 2:3 at [width], the striped placeholder
/// without a poster (or when it fails to load), silent for screen readers.
class PosterImage extends StatelessWidget {
  const PosterImage({super.key, required this.posterUrl, required this.width});

  /// The full image address ([tmdbImage]); `null` shows the placeholder.
  final String? posterUrl;
  final double width;

  @override
  Widget build(BuildContext context) {
    final url = posterUrl;
    return ExcludeSemantics(
      child: SizedBox(
        width: width,
        height: width / SolarisSize.posterRatio,
        child: ClipRRect(
          borderRadius: BorderRadius.circular(SolarisRadius.poster),
          child: url == null
              ? const _Placeholder()
              : Image.network(
                  url,
                  fit: BoxFit.cover,
                  errorBuilder: (_, _, _) => const _Placeholder(),
                  frameBuilder: fadeInImage,
                ),
        ),
      ),
    );
  }
}

class _Placeholder extends StatelessWidget {
  const _Placeholder();

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return CustomPaint(
      painter: _StripePainter(
        background: colors.surface2,
        stripe: colors.textPrimary.withValues(alpha: 0.06),
      ),
    );
  }
}

class _StripePainter extends CustomPainter {
  const _StripePainter({required this.background, required this.stripe});

  final Color background;
  final Color stripe;

  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawRect(Offset.zero & size, Paint()..color = background);
    final paint = Paint()
      ..color = stripe
      ..strokeWidth = 2;
    for (var x = -size.height; x < size.width; x += 9) {
      canvas.drawLine(
        Offset(x, size.height),
        Offset(x + size.height, 0),
        paint,
      );
    }
  }

  @override
  bool shouldRepaint(_StripePainter old) =>
      old.background != background || old.stripe != stripe;
}

/// The marquee date above a poster ("20 NOV", Coming Soon); public for screens that put
/// something on the poster itself (the Coming Soon bookmark).
class PosterDateTag extends StatelessWidget {
  const PosterDateTag({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    // A marquee label: a dotted outline (M-SOON-01, W-HOME-01).
    return DashedBorder(
      style: DashStyle.dotted,
      color: colors.warningText,
      radius: SolarisRadius.xs,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
        child: Text(
          text.toUpperCase(),
          style: context.type.monoS.copyWith(color: colors.warningText),
        ),
      ),
    );
  }
}

class _PosterSkeleton extends StatelessWidget {
  const _PosterSkeleton({required this.size, this.id});

  final PosterSize size;
  final String? id;

  @override
  Widget build(BuildContext context) {
    final width = size.width;
    if (width != null) return Skeleton.poster(id: id, width: width);
    return withTestId(
      id,
      LayoutBuilder(
        builder: (context, constraints) =>
            Skeleton.poster(width: constraints.maxWidth),
      ),
    );
  }
}
