import 'dart:async';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:share_plus/share_plus.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/connection.dart';
import '../../app/data_changes.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_config.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'common.dart';
import 'film_states.dart';

/// M-PERSON-01 · Person page (FR-05.3): photo, name, roles (TMDB's known-for department first,
/// BG-CAT-06, UI-112), born / died, the biography clamped to three lines with Read more, "You've
/// watched N of M films", and the films by role, newest first, with my watched marks (BG-PROF-09,
/// one call per 100 films); each row opens the film. The server lists every catalogue film of
/// the person (BG-CAT-07), so the page needs nothing more for a long filmography.
class PersonScreen extends StatefulWidget {
  const PersonScreen({super.key, required this.personId});

  final int personId;

  @override
  State<PersonScreen> createState() => _PersonScreenState();
}

class _PersonScreenState extends State<PersonScreen>
    with OnReconnect<PersonScreen>, OnDataChange<PersonScreen> {
  static const id = ScreenIds.person;

  api.PersonPageDto? _person;
  Object? _error;
  bool _bioOpen = false;

  late final _states = FilmStates(
    (ids) => AppScope.of(context).api.profile.filmStates(ids: ids),
  );

  @override
  void initState() {
    super.initState();
    _states.addListener(_statesChanged);
  }

  void _statesChanged() => setState(() {});

  @override
  void dispose() {
    _states.dispose();
    super.dispose();
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_person == null && _error == null) unawaited(_load());
  }

  @override
  void onReconnect() =>
      unawaited(_person == null ? _load() : _states.refresh());

  /// A film logged or rated on its page, opened from here.
  @override
  void onDataChanged(Set<DataChange> changes) {
    if (changes.any((change) => change.kind == DataKind.film)) {
      unawaited(_states.refresh());
    }
  }

  Future<void> _load() async {
    setState(() => _error = null);
    try {
      final person = await AppScope.of(context).api.catalog
          .person(id: widget.personId);
      if (!mounted) return;
      setState(() => _person = person);
      unawaited(_states.want(_filmIds(person)));
    } on Object catch (error) {
      if (mounted) setState(() => _error = error);
    }
  }

  /// The page's address on the web, which opens without an account. [button]: where a tablet
  /// points its share sheet.
  Future<void> _share(BuildContext button, String name) async {
    final box = button.findRenderObject()! as RenderBox;
    await SharePlus.instance.share(
      ShareParams(
        text:
            '$name on Solaris: '
            '${Uri.parse(ApiConfig.webBaseUrl()).resolve(Paths.person(widget.personId))}',
        sharePositionOrigin: box.localToGlobal(Offset.zero) & box.size,
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final error = _error;
    if (error != null && isNotFound(error)) {
      return const MissingScreen(screenId: ScreenIds.person);
    }
    final person = _person;
    return SolarisScaffold(
      id: id,
      appBar: SolarisAppBar(
        actions: [
          if (person != null)
            Builder(
              builder: (context) => TestId(
                '$id.share',
                child: IconButton(
                  tooltip: 'Share',
                  onPressed: () => unawaited(_share(context, person.name)),
                  icon: const Icon(Symbols.share_rounded),
                ),
              ),
            ),
        ],
      ),
      body: person != null
          ? _body(person)
          : error != null
          ? ErrorState(id: '$id.error', onRetry: () => unawaited(_load()))
          : const Column(
              children: [
                Skeleton(width: 120, height: 120),
                SizedBox(height: SolarisSpacing.s4),
                Skeleton.row(),
                Skeleton.row(),
                Skeleton.row(),
              ],
            ),
    );
  }

  Widget _body(api.PersonPageDto person) {
    final colors = context.colors;
    final type = context.type;
    final born = calendarDate(person.birthday);
    final died = calendarDate(person.deathday);
    final known = switch (person.knownForDepartment) {
      'Directing' => 'Director',
      'Acting' => 'Actor',
      final other => other,
    };
    final roles = <String>{
      if (known != null && known.isNotEmpty) known,
      if (person.directed.isNotEmpty) 'Director',
      if (person.acted.isNotEmpty) 'Actor',
    }.toList();
    final ids = _filmIds(person);
    final seen = ids.where((id) => _states[id]?.watched ?? false).length;
    final directed = [...person.directed]
      ..sort((a, b) => (b.releaseYear ?? 0).compareTo(a.releaseYear ?? 0));
    final acted = [...person.acted]
      ..sort(
        (a, b) => (b.film.releaseYear ?? 0).compareTo(a.film.releaseYear ?? 0),
      );
    final bio = person.biography.trim();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          crossAxisAlignment: CrossAxisAlignment.center,
          children: [
            TestId(
              '$id.photo',
              child: Avatar(
                name: person.name,
                photoUrl: tmdbImage(person.profilePath, size: TmdbSize.w185),
                size: 112,
              ),
            ),
            const SizedBox(width: SolarisSpacing.s4),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  TestId(
                    '$id.name',
                    child: Semantics(
                      header: true,
                      child: DisplayText(
                        person.name,
                        style: type.displayL.copyWith(
                          color: colors.textPrimary,
                        ),
                      ),
                    ),
                  ),
                  if (roles.isNotEmpty) ...[
                    const SizedBox(height: SolarisSpacing.s2),
                    Wrap(
                      spacing: SolarisSpacing.s2,
                      runSpacing: SolarisSpacing.s1,
                      children: [
                        for (final role in roles) RoleBadge(text: role),
                      ],
                    ),
                  ],
                  if (born != null) ...[
                    const SizedBox(height: SolarisSpacing.s2),
                    Text(
                      [
                        'Born ${born.day} ${monthShort(born)} ${born.year}',
                        if (died != null)
                          'Died ${died.day} ${monthShort(died)} ${died.year}',
                      ].join(' · '),
                      style: type.bodyM.copyWith(color: colors.textSecondary),
                    ),
                  ],
                ],
              ),
            ),
          ],
        ),
        const SizedBox(height: SolarisSpacing.s5),
        if (bio.isEmpty)
          Text(
            'No biography yet.',
            style: type.bodyL.copyWith(color: colors.textTertiary),
          )
        else
          _biography(bio, type.bodyL.copyWith(color: colors.textSecondary)),
        if (seen > 0) ...[
          const SizedBox(height: SolarisSpacing.s4),
          TestId(
            '$id.watched-count',
            child: Row(
              children: [
                Icon(
                  Symbols.check_circle_rounded,
                  size: 20,
                  color: colors.successText,
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  child: Text(
                    "You've watched $seen of ${ids.length} "
                    '${ids.length == 1 ? 'film' : 'films'}',
                    style: type.bodyM.copyWith(color: colors.textSecondary),
                  ),
                ),
              ],
            ),
          ),
        ],
        if (directed.isEmpty && acted.isEmpty) ...[
          const SizedBox(height: SolarisSpacing.s6),
          EmptyState(
            id: '$id.no-films',
            title: 'No films listed for ${person.name} yet.',
          ),
        ],
        if (directed.isNotEmpty) ...[
          const SizedBox(height: SolarisSpacing.s6),
          SectionTitle('Directed', trailing: Eyebrow(_count(directed.length))),
          for (final film in directed)
            _CreditRow(
              id: '$id.directed.${film.id}',
              film: film,
              role: 'Director',
              watched: watchedLabel(_states[film.id]),
            ),
        ],
        if (acted.isNotEmpty) ...[
          const SizedBox(height: SolarisSpacing.s6),
          SectionTitle('Acted in', trailing: Eyebrow(_count(acted.length))),
          for (final credit in acted)
            _CreditRow(
              id: '$id.acted.${credit.film.id}',
              film: credit.film,
              role: credit.character,
              watched: watchedLabel(_states[credit.film.id]),
            ),
        ],
        const Attribution(id: '$id.attribution'),
      ],
    );
  }

  /// Three lines, and Read more when the text needs more at this width and text size.
  Widget _biography(String bio, TextStyle style) => LayoutBuilder(
    builder: (context, constraints) {
      final painter = TextPainter(
        text: TextSpan(
          text: bio,
          style: DefaultTextStyle.of(context).style.merge(style),
        ),
        maxLines: 3,
        textDirection: Directionality.of(context),
        textScaler: MediaQuery.textScalerOf(context),
      )..layout(maxWidth: constraints.maxWidth);
      final long = painter.didExceedMaxLines;
      painter.dispose();
      return Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          TestId(
            '$id.biography',
            child: Text(
              bio,
              maxLines: _bioOpen ? null : 3,
              overflow: _bioOpen ? null : TextOverflow.ellipsis,
              style: style,
            ),
          ),
          if (long)
            TextAction(
              id: '$id.read-more',
              label: _bioOpen ? 'Show less' : 'Read more',
              icon: _bioOpen
                  ? Symbols.expand_less_rounded
                  : Symbols.expand_more_rounded,
              onTap: () => setState(() => _bioOpen = !_bioOpen),
            ),
        ],
      );
    },
  );

  static String _count(int n) => n == 1 ? '1 film' : '$n films';

  /// Every film of the filmography once.
  static List<int> _filmIds(api.PersonPageDto person) => {
    for (final film in person.directed) film.id,
    for (final credit in person.acted) credit.film.id,
  }.toList();
}

/// One film of the filmography: poster, title, year · role, and "✓ Watched" when I have; it
/// opens the film.
class _CreditRow extends StatelessWidget {
  const _CreditRow({
    required this.id,
    required this.film,
    this.role,
    this.watched,
  });

  final String id;
  final api.FilmCardDto film;
  final String? role;

  /// "Watched" / "Watched 2×" (BG-PROF-09), or `null`.
  final String? watched;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final detail = [
      if (film.releaseYear != null) '${film.releaseYear}',
      if (role != null && role!.isNotEmpty) role!,
    ].join(' · ');
    return FilmLink(
      id: id,
      filmId: film.id,
      title: film.title,
      child: Container(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
        decoration: BoxDecoration(
          border: Border(bottom: BorderSide(color: colors.outlineSubtle)),
        ),
        child: Row(
          children: [
            ExcludeSemantics(
              child: PosterCard(
                filmId: film.id,
                title: film.title,
                year: film.releaseYear,
                posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w185),
                size: PosterSize.s,
              ),
            ),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    film.title,
                    style: type.titleM.copyWith(color: colors.textPrimary),
                  ),
                  if (detail.isNotEmpty)
                    Text(
                      detail,
                      style: type.bodyM.copyWith(color: colors.textSecondary),
                    ),
                ],
              ),
            ),
            if (watched != null) ...[
              const SizedBox(width: SolarisSpacing.s2),
              WatchedMark(id: '$id.watched', label: watched!),
            ],
            Icon(Symbols.chevron_right_rounded, color: colors.textTertiary),
          ],
        ),
      ),
    );
  }
}
