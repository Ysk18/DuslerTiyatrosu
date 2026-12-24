import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../app/paths.dart';
import '../theme/solaris_theme.dart';
import 'countdown.dart';
import 'links.dart';
import 'poster_card.dart';
import 'user_chip.dart';

/// The states of a Movie Night as C-NIGHT-CARD shows them (`awaiting_pick` included).
enum NightCardState {
  voting,
  awaitingPick,
  joinable,
  result,
  live,
  ended,
  cancelled,
}

/// C-NIGHT-CARD: a Movie Night in a room's timeline or on Home; the card opens the night
/// (M-NIGHT-03).
///
/// The full card has the premiere poster (a collage of [posterUrls] under a dark gradient),
/// the eyebrow, the title, [details], the countdown to [deadline], [progress] ("6 of 7 voted"),
/// the people and up to two actions; [compact] is Home's row, with the first posters of a vote
/// fanned out between its state and its action. [changed] adds the "time
/// changed" badge; [disabledReason] explains a disabled Join ("Voting has closed").
class NightCard extends StatelessWidget {
  const NightCard({
    super.key,
    this.id,
    required this.nightId,
    required this.state,
    required this.title,
    this.eyebrow,
    this.details,
    this.deadline,
    this.deadlinePrefix = 'Closes in',
    this.progress,
    this.people = const [],
    this.posterUrls = const [],
    this.primaryAction,
    this.secondaryAction,
    this.changed = false,
    this.disabledReason,
    this.note,
    this.compact = false,
  });

  final String? id;
  final String nightId;
  final NightCardState state;
  final String title;

  /// "MOVIE NIGHT · VOTING"; built from [state] when not given.
  final String? eyebrow;

  /// "Voting closes Thu 23:00 · starts Fri 21:00".
  final String? details;
  final DateTime? deadline;
  final String deadlinePrefix;
  final String? progress;

  /// Names of the people who joined (the first few get avatars).
  final List<String> people;
  final List<String?> posterUrls;

  /// Join / Vote (a `Button`), and Details.
  final Widget? primaryAction;
  final Widget? secondaryAction;
  final bool changed;
  final String? disabledReason;

  /// The card's last line on the full card: a cancelled night's quoted note
  /// (M-NIGHT-08.cancelled).
  final Widget? note;
  final bool compact;

  String get _eyebrow =>
      eyebrow ??
      switch (state) {
        NightCardState.voting => 'Movie Night · Voting',
        NightCardState.awaitingPick => 'Movie Night · Creator picks',
        NightCardState.joinable => 'Movie Night',
        NightCardState.result => 'Movie Night · Result',
        NightCardState.live => 'Now playing',
        NightCardState.ended => 'Movie Night · Ended',
        NightCardState.cancelled => 'Movie Night · Cancelled',
      };

  /// The compact card's eyebrow: a pill while it asks for something (vote now, now playing),
  /// quiet text otherwise.
  Widget _eyebrowPill(BuildContext context, Color quiet) {
    final colors = context.colors;
    final type = context.type;
    final (
      Color? background,
      Color foreground,
      IconData? icon,
    ) = switch (state) {
      NightCardState.voting => (
        colors.warningText,
        colors.surface0,
        Symbols.how_to_vote_rounded,
      ),
      NightCardState.live => (
        colors.accentFill,
        colors.accentOnFill,
        Symbols.play_circle_rounded,
      ),
      _ => (null, quiet, null),
    };
    final text = Text(
      _eyebrow.toUpperCase(),
      style: type.monoS.copyWith(
        color: foreground,
        fontWeight: FontWeight.w600,
      ),
    );
    if (background == null) return text;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 3),
      decoration: BoxDecoration(
        color: background,
        borderRadius: BorderRadius.circular(SolarisRadius.xs),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, size: 14, fill: 1, color: foreground),
          const SizedBox(width: 4),
          Flexible(child: text),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final live = state == NightCardState.live;
    final cancelled = state == NightCardState.cancelled;
    final ended = state == NightCardState.ended;
    final eyebrowColor = cancelled || ended
        ? colors.textTertiary
        : live
        ? colors.accentText
        : colors.accentText;

    final badge = changed
        ? Container(
            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
            decoration: BoxDecoration(
              color: colors.warningContainer,
              borderRadius: BorderRadius.circular(SolarisRadius.xs),
            ),
            child: Text(
              'TIME CHANGED',
              style: type.monoS.copyWith(color: colors.warningText),
            ),
          )
        : null;

    final actions = [?primaryAction, ?secondaryAction];
    final reason = disabledReason;

    Widget body;
    if (compact || ended) {
      // Several films in the vote take width: the state goes over them, the action under them.
      final fanned = compact && !ended && posterUrls.length > 1;
      final tags = Wrap(
        spacing: SolarisSpacing.s1 + 2,
        runSpacing: SolarisSpacing.s1,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [_eyebrowPill(context, eyebrowColor), ?badge],
      );
      final row = Row(
        children: [
          if (fanned)
            _Fan(urls: posterUrls.take(3).toList())
          else
            _Thumb(url: posterUrls.isEmpty ? null : posterUrls.first),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              mainAxisSize: MainAxisSize.min,
              children: [
                if (!fanned) ...[tags, const SizedBox(height: 2)],
                Text(
                  title,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: type.titleM.copyWith(
                    decoration: cancelled ? TextDecoration.lineThrough : null,
                  ),
                ),
                if (details != null)
                  Text(
                    details!,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: type.bodyM.copyWith(color: colors.textSecondary),
                  ),
              ],
            ),
          ),
          if (primaryAction != null && !fanned) ...[
            const SizedBox(width: SolarisSpacing.s2),
            primaryAction!,
          ] else if (primaryAction == null)
            Icon(Symbols.chevron_right_rounded, color: colors.textTertiary),
        ],
      );
      body = Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s3),
        child: fanned
            ? Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                mainAxisSize: MainAxisSize.min,
                children: [
                  tags,
                  const SizedBox(height: SolarisSpacing.s3),
                  row,
                  if (primaryAction case final action?) ...[
                    const SizedBox(height: SolarisSpacing.s3),
                    Row(children: [Expanded(child: action)]),
                  ],
                ],
              )
            : row,
      );
    } else {
      body = Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          SizedBox(
            height: 128,
            child: Stack(
              fit: StackFit.expand,
              children: [
                Row(
                  children: [
                    for (final url
                        in posterUrls.isEmpty ? [null] : posterUrls.take(5))
                      Expanded(child: _Thumb(url: url, fill: true)),
                  ],
                ),
                DecoratedBox(
                  decoration: BoxDecoration(gradient: colors.scrimPoster),
                ),
                Positioned(
                  left: SolarisSpacing.s4,
                  right: SolarisSpacing.s4,
                  bottom: SolarisSpacing.s3,
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Row(
                        children: [
                          Flexible(
                            child: Text(
                              _eyebrow.toUpperCase(),
                              style: type.monoS.copyWith(color: eyebrowColor),
                            ),
                          ),
                          if (badge != null) ...[
                            const SizedBox(width: SolarisSpacing.s1 + 2),
                            badge,
                          ],
                        ],
                      ),
                      const SizedBox(height: 2),
                      Text(
                        title.toUpperCase(),
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: type.displayM.copyWith(
                          color: colors.accentOnFill,
                          decoration: cancelled
                              ? TextDecoration.lineThrough
                              : null,
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
          Padding(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              mainAxisSize: MainAxisSize.min,
              children: [
                if (details != null)
                  Text(
                    details!,
                    style: type.bodyM.copyWith(color: colors.textSecondary),
                  ),
                if (deadline != null || progress != null) ...[
                  const SizedBox(height: SolarisSpacing.s3),
                  Wrap(
                    spacing: SolarisSpacing.s3,
                    runSpacing: SolarisSpacing.s2,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      if (deadline != null)
                        Countdown(target: deadline!, prefix: deadlinePrefix),
                      if (progress != null)
                        Text(
                          progress!,
                          style: type.bodyM.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                    ],
                  ),
                ],
                if (people.isNotEmpty) ...[
                  const SizedBox(height: SolarisSpacing.s3),
                  _People(names: people),
                ],
                // A disabled action says why above it, with an info icon
                // (M-NIGHT-08.too-late-to-join); otherwise the reason ends the card.
                if (reason != null && actions.isNotEmpty) ...[
                  const SizedBox(height: SolarisSpacing.s3),
                  Row(
                    children: [
                      Icon(
                        Symbols.info_rounded,
                        size: 16,
                        color: colors.textSecondary,
                      ),
                      const SizedBox(width: SolarisSpacing.s1 + 2),
                      Expanded(
                        child: Text(
                          reason,
                          style: type.labelM.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                      ),
                    ],
                  ),
                ],
                if (actions.isNotEmpty) ...[
                  const SizedBox(height: SolarisSpacing.s3),
                  Row(
                    children: [
                      for (var i = 0; i < actions.length; i++) ...[
                        if (i > 0) const SizedBox(width: SolarisSpacing.s2),
                        Expanded(child: actions[i]),
                      ],
                    ],
                  ),
                ],
                if (reason != null && actions.isEmpty) ...[
                  const SizedBox(height: SolarisSpacing.s2),
                  Text(
                    reason,
                    style: type.labelM.copyWith(color: colors.textTertiary),
                  ),
                ],
                if (note != null) ...[
                  const SizedBox(height: SolarisSpacing.s3),
                  note!,
                ],
              ],
            ),
          ),
        ],
      );
    }

    final card = Opacity(
      opacity: cancelled ? 0.7 : 1,
      child: Container(
        clipBehavior: Clip.antiAlias,
        decoration: BoxDecoration(
          color: live || state == NightCardState.voting
              ? Color.alphaBlend(
                  colors.accentContainer.withValues(alpha: 0.35),
                  colors.surface2,
                )
              : colors.surface2,
          borderRadius: BorderRadius.circular(SolarisRadius.l),
          border: Border.all(
            color: live || state == NightCardState.voting
                ? colors.accentFill.withValues(alpha: 0.8)
                : colors.outlineSubtle,
          ),
        ),
        child: body,
      ),
    );
    return AppLink(
      id: id,
      path: Paths.night(nightId),
      label: 'Movie Night: $title. $_eyebrow',
      keepChildSemantics: true,
      child: card,
    );
  }
}

class _Thumb extends StatelessWidget {
  const _Thumb({this.url, this.fill = false});

  final String? url;
  final bool fill;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final placeholder = ColoredBox(color: colors.surface3);
    final image = url == null
        ? placeholder
        : Image.network(
            url!,
            fit: BoxFit.cover,
            errorBuilder: (_, _, _) => placeholder,
          );
    if (fill) return image;
    if (url == null) return const PosterImage(posterUrl: null, width: 40);
    return ClipRRect(
      borderRadius: BorderRadius.circular(SolarisRadius.poster),
      child: SizedBox(width: 40, height: 60, child: image),
    );
  }
}

/// The posters of the films in a vote, each partly over the next.
class _Fan extends StatelessWidget {
  const _Fan({required this.urls});

  final List<String?> urls;

  static const _step = 26.0;

  @override
  Widget build(BuildContext context) => SizedBox(
    width: 40 + (urls.length - 1) * _step,
    height: 60,
    child: Stack(
      children: [
        for (var i = urls.length - 1; i >= 0; i--)
          Positioned(
            left: i * _step,
            child: _Thumb(url: urls[i]),
          ),
      ],
    ),
  );
}

class _People extends StatelessWidget {
  const _People({required this.names});

  final List<String> names;

  @override
  Widget build(BuildContext context) {
    final shown = names.take(4).toList();
    return Row(
      children: [
        SizedBox(
          width: 24.0 + (shown.length - 1) * 16,
          height: 24,
          child: Stack(
            children: [
              for (var i = 0; i < shown.length; i++)
                Positioned(
                  left: i * 16.0,
                  child: Avatar(name: shown[i], size: 24),
                ),
            ],
          ),
        ),
        const SizedBox(width: SolarisSpacing.s2),
        Expanded(
          child: Text(
            names.length <= 3
                ? names.join(', ')
                : '${names.take(2).join(', ')} and ${names.length - 2} more',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: context.type.labelM.copyWith(
              color: context.colors.textSecondary,
            ),
          ),
        ),
      ],
    );
  }
}
