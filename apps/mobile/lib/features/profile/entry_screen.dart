import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/connection.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'diary_parts.dart';
import 'entry_editor.dart';
import 'parts.dart';
import 'refresh.dart';

const _id = ScreenIds.diaryEntry;

/// One diary entry to read (M-DIARY-03.entry-detail, FR-08.4): the day, the rating in this log,
/// the rewatch mark and the whole review. Mine has ⋯ with Edit (the edit sheet) and Delete. The
/// entry comes from the diary (`extra`) and is read again when the page is shown again; a link is
/// read on its own (`GET /api/diary/{id}`, BG-PROF-15), and while that answers nothing my newest
/// diary pages are searched; anything else is not found.
class EntryScreen extends StatefulWidget {
  const EntryScreen({super.key, required this.entryId, this.args});

  final String entryId;
  final EntryArgs? args;

  @override
  State<EntryScreen> createState() => _EntryScreenState();
}

class _EntryScreenState extends State<EntryScreen>
    with OnReconnect, ShownAgain {
  Load<EntryArgs> _entry = const Loading();
  String? _me;
  num? _currentRating;
  bool _started = false;
  int _asked = 0;

  bool get _owner {
    final entry = _entry;
    return _me != null &&
        entry is Ready<EntryArgs> &&
        sameUser(entry.data.username, _me!);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    unawaited(_load(given: widget.args));
  }

  @override
  void onShownAgain() => unawaited(_load());

  @override
  void onReconnect() => unawaited(_load());

  Future<void> _load({EntryArgs? given}) async {
    final asked = ++_asked;
    final api = AppScope.of(context).api;
    final result = await load(() async {
      final me = _me = await myUsername(context);
      if (given != null && given.entry.id == widget.entryId) return given;
      return readEntry(api, me, widget.entryId);
    });
    if (!mounted || asked != _asked) return;
    setState(() {
      switch (result) {
        case Ready(data: null) || Hidden():
          _entry = const Hidden();
        case Ready(data: final EntryArgs args):
          _entry = Ready(args);
        case Failed(:final error):
          _entry = keepShown(_entry, Failed(error));
        case Loading():
          break;
      }
    });
    await _loadRating();
  }

  /// My current rating of the film, which is not always the one of this log.
  Future<void> _loadRating() async {
    final entry = _entry;
    if (entry is! Ready<EntryArgs> || !_owner) return;
    try {
      final state = await AppScope.of(context).api.profile
          .filmState(filmId: entry.data.entry.film.id);
      if (mounted) setState(() => _currentRating = state.rating);
    } on DioException {
      // The current rating line is optional.
    }
  }

  Future<void> _edit(EntryArgs args) async {
    final edited = await showEntryEditor(context, args);
    if (edited == null || !mounted) return;
    final entry = edited.entry;
    if (entry == null) {
      leaveScreen(context, result: true);
      return;
    }
    setState(() => _entry = Ready(EntryArgs(entry, username: args.username)));
    await _loadRating();
  }

  Future<void> _delete(DiaryEntryDto entry) async {
    final deleted = await deleteEntry(
      context,
      id: '$_id.delete-dialog',
      entry: entry,
    );
    if (deleted && mounted) leaveScreen(context, result: true);
  }

  @override
  Widget build(BuildContext context) {
    final entry = _entry;
    return switch (entry) {
      Loading() => const LoadingScreen(id: _id, title: 'Diary entry'),
      Hidden() => const HiddenScreen(id: _id),
      Failed() => FailedScreen(id: _id, title: 'Diary entry', onRetry: _load),
      Ready(:final data) => _detail(data),
    };
  }

  Widget _detail(EntryArgs args) {
    final colors = context.colors;
    final type = context.type;
    final entry = args.entry;
    final film = FilmRef.fromProfile(entry.film);
    final owner = _owner;
    final review = entry.review;
    final rating = entry.rating;
    final current = _currentRating;
    final meta = [
      if (film.year != null) '${film.year}',
      ?film.director,
    ].join(' · ');
    void openFilm() => unawaited(context.push(Paths.film(film.id)));

    final lines = [
      _Line(
        icon: Symbols.calendar_today_rounded,
        label: 'Watched',
        value: Text(
          '${weekdayName(parseDay(entry.watchedOn))} '
          '${longDate(parseDay(entry.watchedOn))}',
          style: type.titleM.copyWith(fontSize: 15),
        ),
      ),
      _Line(
        icon: Symbols.star_rounded,
        label: 'Rating in this log',
        value: _rating(rating),
      ),
      if (owner && current != null)
        _Line(
          icon: Symbols.history_rounded,
          label: 'Your current rating for this film',
          quiet: true,
          value: _rating(current, small: true),
        ),
      if (entry.rewatch)
        _Line(
          icon: Symbols.replay_rounded,
          label: 'Rewatch',
          value: Text('Yes', style: type.titleM.copyWith(fontSize: 15)),
        ),
    ];

    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: 'Diary entry',
        actions: [
          if (owner)
            EntryMenu(
              id: _id,
              title: entry.film.title,
              onEdit: () => unawaited(_edit(args)),
              onDelete: () => unawaited(_delete(entry)),
            ),
        ],
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              FilmLink(
                filmId: film.id,
                title: film.title,
                child: PosterImage(
                  posterUrl: tmdbImage(entry.film.posterPath),
                  width: 104,
                ),
              ),
              const SizedBox(width: SolarisSpacing.s4),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const SizedBox(height: SolarisSpacing.s1),
                    DisplayText(film.title, style: type.displayM),
                    if (meta.isNotEmpty) ...[
                      const SizedBox(height: SolarisSpacing.s1),
                      Text(
                        meta.toUpperCase(),
                        style: type.monoS.copyWith(
                          color: colors.textSecondary,
                          letterSpacing: 0.9,
                        ),
                      ),
                    ],
                    if (!owner) ...[
                      const SizedBox(height: SolarisSpacing.s1),
                      Text(
                        '@${args.username}',
                        style: type.bodyM.copyWith(color: colors.textSecondary),
                      ),
                    ],
                    QuietLink(
                      id: '$_id.film-page',
                      label: 'Film page',
                      onTap: openFilm,
                    ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s4),
          ClipRRect(
            borderRadius: BorderRadius.circular(SolarisRadius.l - 2),
            child: ColoredBox(
              color: colors.surface1,
              child: Column(
                children: [
                  for (final (i, line) in lines.indexed) ...[
                    if (i > 0) Divider(color: colors.surface0, height: 1),
                    line,
                  ],
                ],
              ),
            ),
          ),
          if (review != null) ...[
            const SizedBox(height: SolarisSpacing.s4),
            ..._reviewPart(entry, review, owner: owner),
          ],
        ],
      ),
    );
  }

  Widget _rating(num? rating, {bool small = false}) {
    final colors = context.colors;
    final type = context.type;
    if (rating == null) {
      return Text(
        'No rating',
        style: type.labelL.copyWith(color: colors.textTertiary),
      );
    }
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        RatingStars(value: rating.toDouble(), size: small ? 13 : 16),
        const SizedBox(width: SolarisSpacing.s2),
        ExcludeSemantics(
          child: Text(
            stars(rating),
            style: small
                ? type.labelM.copyWith(color: colors.textSecondary)
                : type.labelL.copyWith(color: colors.accentText),
          ),
        ),
      ],
    );
  }

  List<Widget> _reviewPart(
    DiaryEntryDto entry,
    ReviewDto review, {
    required bool owner,
  }) {
    final colors = context.colors;
    final type = context.type;
    final text = withTestId(
      '$_id.text',
      Text(review.text, style: type.bodyL.copyWith(fontSize: 15)),
    );
    return [
      Row(
        children: [
          Flexible(
            child: Semantics(
              header: true,
              child: DisplayText(
                owner ? 'Your review' : 'Review',
                style: type.displayS,
              ),
            ),
          ),
          if (owner && review.spoiler) ...[
            const SizedBox(width: SolarisSpacing.s2),
            const SpoilerLabel(id: '$_id.spoiler'),
          ],
        ],
      ),
      const SizedBox(height: SolarisSpacing.s2),
      if (review.spoiler && !owner)
        SpoilerVeil(
          id: '$_id.show-spoiler',
          filmTitle: entry.film.title,
          child: text,
        )
      else
        text,
      if (owner && review.spoiler) ...[
        const SizedBox(height: SolarisSpacing.s2),
        Text(
          'Others see this review blurred until they tap it.',
          style: type.labelM.copyWith(
            color: colors.textTertiary,
            fontWeight: FontWeight.w400,
          ),
        ),
      ],
    ];
  }
}

/// One line of the entry's card: an icon, its name and the value.
class _Line extends StatelessWidget {
  const _Line({
    required this.icon,
    required this.label,
    required this.value,
    this.quiet = false,
  });

  final IconData icon;
  final String label;
  final Widget value;
  final bool quiet;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final color = quiet ? colors.textTertiary : colors.textSecondary;
    return Container(
      constraints: BoxConstraints(minHeight: quiet ? 44 : 52),
      padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4 - 2),
      child: Row(
        children: [
          Icon(icon, size: 20, color: color),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(
            child: Text(
              label,
              style: context.type.bodyM.copyWith(color: color),
            ),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          value,
        ],
      ),
    );
  }
}
