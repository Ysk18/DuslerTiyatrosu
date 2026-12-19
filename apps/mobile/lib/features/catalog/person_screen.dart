import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../system/not_found_screen.dart';
import 'parts.dart';
import 'tmdb.dart';

/// Biographies longer than this are cut to three lines until "Read more".
const _longBiography = 200;

const _months = [
  'Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', //
  'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec',
];

/// `1959-01-26` → `26 Jan 1959`; `null` for anything else.
String? formatDate(String? value) {
  final match = RegExp(r'^(\d{4})-(\d{2})-(\d{2})$').firstMatch(value ?? '');
  if (match == null) return null;
  final month = int.parse(match[2]!);
  if (month < 1 || month > 12) return null;
  return '${int.parse(match[3]!)} ${_months[month - 1]} ${match[1]}';
}

enum _Status { loading, ok, notFound, error }

/// M-PERSON-01: the person page (FR-05.4, UC-05.1 A1). Photo, roles, dates, biography and the
/// filmography grouped as Directed and Acted in, newest first; a film opens its page. The films
/// the user watched are marked; when that does not load, none are.
class PersonScreen extends StatefulWidget {
  const PersonScreen({super.key, required this.id});

  /// The address segment; only a positive number is a person id.
  final String id;

  @override
  State<PersonScreen> createState() => _PersonScreenState();
}

class _PersonScreenState extends State<PersonScreen> {
  _Status _status = _Status.loading;
  PersonPageDto? _person;
  int? _personId;
  Set<int> _watched = const {};

  @override
  void initState() {
    super.initState();
    _personId = parseTmdbId(widget.id);
    if (_personId == null) _status = _Status.notFound;
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_personId != null && _person == null && _status == _Status.loading) {
      _load();
    }
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    setState(() => _status = _Status.loading);
    try {
      final person = await api.catalog.person(id: _personId!);
      if (!mounted) return;
      setState(() {
        _person = person;
        _status = _Status.ok;
      });
      unawaited(_loadWatched(person));
    } on DioException catch (error) {
      if (!mounted) return;
      final status = ApiError.from(error).status;
      setState(
        () => _status = status == 404 ? _Status.notFound : _Status.error,
      );
    }
  }

  Future<void> _loadWatched(PersonPageDto person) async {
    final films = _filmIds(person);
    if (films.isEmpty) return;
    try {
      final answer = await AppScope.of(context).api.profile
          .watchedFilms(films: films.join(','));
      if (mounted) setState(() => _watched = answer.films.toSet());
    } on DioException {
      // The filmography still works without the marks.
    }
  }

  @override
  Widget build(BuildContext context) => switch (_status) {
    _Status.notFound => const NotFoundScreen(),
    _Status.loading => TestId(
      ScreenIds.person,
      child: Scaffold(
        appBar: AppBar(),
        body: const Center(child: CircularProgressIndicator()),
      ),
    ),
    _Status.error => TestId(
      ScreenIds.person,
      child: Scaffold(
        appBar: AppBar(),
        body: LoadFailed(screenId: ScreenIds.person, retry: _load),
      ),
    ),
    _Status.ok => TestId(
      ScreenIds.person,
      child: _Person(person: _person!, watched: _watched),
    ),
  };
}

/// The films of [person], each once: they may have directed and acted in the same one.
Set<int> _filmIds(PersonPageDto person) => {
  for (final film in person.directed) film.id,
  for (final credit in person.acted) credit.film.id,
};

class _Person extends StatelessWidget {
  const _Person({required this.person, required this.watched});

  final PersonPageDto person;
  final Set<int> watched;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    final photo = tmdbImage(person.profilePath, 'w185');
    final born = formatDate(person.birthday);
    final died = formatDate(person.deathday);
    final dates = born != null && died != null
        ? '$born – $died'
        : born != null
        ? 'Born $born'
        : died != null
        ? 'Died $died'
        : null;
    final films = _filmIds(person).length;
    final roles = [
      if (person.directed.isNotEmpty) 'DIRECTOR',
      if (person.acted.isNotEmpty) 'ACTOR',
    ];

    return Scaffold(
      appBar: AppBar(),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(
          SolarisSpacing.s4,
          0,
          SolarisSpacing.s4,
          SolarisSpacing.s8,
        ),
        children: [
          Row(
            children: [
              CircleAvatar(
                radius: SolarisSize.avatarL * 0.65,
                backgroundColor: palette.surface2,
                foregroundImage: photo == null ? null : NetworkImage(photo),
                onForegroundImageError: photo == null ? null : (_, _) {},
                child: Icon(Icons.person, color: palette.textTertiary),
              ),
              const SizedBox(width: SolarisSpacing.s4),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    TestId(
                      '${ScreenIds.person}.name',
                      child: Text(
                        person.name.toUpperCase(),
                        style: SolarisText.displayM.copyWith(
                          color: palette.textPrimary,
                        ),
                      ),
                    ),
                    if (roles.isNotEmpty) ...[
                      const SizedBox(height: SolarisSpacing.s1),
                      Wrap(
                        spacing: SolarisSpacing.s2,
                        children: [
                          for (final role in roles)
                            Container(
                              padding: const EdgeInsets.symmetric(
                                horizontal: SolarisSpacing.s2,
                                vertical: SolarisSpacing.s1,
                              ),
                              decoration: BoxDecoration(
                                color: role == 'DIRECTOR'
                                    ? palette.accentContainer
                                    : palette.surface2,
                                borderRadius: BorderRadius.circular(
                                  SolarisRadius.xs,
                                ),
                              ),
                              child: Text(
                                role,
                                style: SolarisText.monoS.copyWith(
                                  color: role == 'DIRECTOR'
                                      ? palette.accentText
                                      : palette.textSecondary,
                                ),
                              ),
                            ),
                        ],
                      ),
                    ],
                    if (dates != null) ...[
                      const SizedBox(height: SolarisSpacing.s1),
                      Text(
                        dates,
                        style: text.bodySmall?.copyWith(
                          color: palette.textSecondary,
                        ),
                      ),
                    ],
                  ],
                ),
              ),
            ],
          ),
          if (person.biography.isNotEmpty) ...[
            const SizedBox(height: SolarisSpacing.s4),
            _Biography(text: person.biography),
          ],
          if (watched.isNotEmpty) ...[
            const SizedBox(height: SolarisSpacing.s4),
            TestId(
              '${ScreenIds.person}.watched',
              child: Row(
                children: [
                  Icon(
                    Icons.check_circle,
                    size: SolarisSpacing.s5,
                    color: palette.successText,
                  ),
                  const SizedBox(width: SolarisSpacing.s2),
                  Expanded(
                    child: Text(
                      "You've watched ${watched.length} of their $films ${films == 1 ? 'film' : 'films'}",
                      style: text.bodyMedium,
                    ),
                  ),
                ],
              ),
            ),
          ],
          if (person.directed.isNotEmpty) ...[
            const SizedBox(height: SolarisSpacing.s6),
            _Credits(
              id: 'directed',
              title: 'DIRECTED',
              watched: watched,
              rows: [
                for (final film in person.directed)
                  (film: film, role: 'Director'),
              ],
            ),
          ],
          if (person.acted.isNotEmpty) ...[
            const SizedBox(height: SolarisSpacing.s6),
            _Credits(
              id: 'acted',
              title: 'ACTED IN',
              watched: watched,
              rows: [
                for (final credit in person.acted)
                  (film: credit.film, role: credit.character ?? 'Actor'),
              ],
            ),
          ],
          const SizedBox(height: SolarisSpacing.s6),
          Text(
            films == 0
                ? 'No films listed for ${person.name} yet.'
                : 'Some of their films may not be listed yet.',
            style: text.bodyMedium?.copyWith(color: palette.textSecondary),
          ),
          const SizedBox(height: SolarisSpacing.s8),
          const TmdbAttribution(screenId: ScreenIds.person),
        ],
      ),
    );
  }
}

class _Biography extends StatefulWidget {
  const _Biography({required this.text});

  final String text;

  @override
  State<_Biography> createState() => _BiographyState();
}

class _BiographyState extends State<_Biography> {
  bool _open = false;

  @override
  Widget build(BuildContext context) {
    final long = widget.text.length > _longBiography;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          widget.text,
          maxLines: long && !_open ? 3 : null,
          overflow: long && !_open ? TextOverflow.ellipsis : null,
          style: Theme.of(context).textTheme.bodyLarge,
        ),
        if (long)
          TestId(
            '${ScreenIds.person}.read-more',
            child: TextButton(
              onPressed: () => setState(() => _open = !_open),
              child: Text(_open ? 'Show less' : 'Read more'),
            ),
          ),
      ],
    );
  }
}

class _Credits extends StatelessWidget {
  const _Credits({
    required this.id,
    required this.title,
    required this.watched,
    required this.rows,
  });

  /// `directed` or `acted`: a row is `M-PERSON-01.<id>.<film id>`.
  final String id;
  final String title;
  final Set<int> watched;
  final List<({FilmCardDto film, String role})> rows;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          children: [
            Expanded(
              child: Text(
                title,
                style: SolarisText.displayS.copyWith(
                  color: palette.textPrimary,
                ),
              ),
            ),
            Text(
              rows.length == 1 ? '1 FILM' : '${rows.length} FILMS',
              style: SolarisText.monoS.copyWith(color: palette.textSecondary),
            ),
          ],
        ),
        const SizedBox(height: SolarisSpacing.s2),
        for (final (:film, :role) in rows)
          TestId(
            '${ScreenIds.person}.$id.${film.id}',
            child: ListTile(
              contentPadding: EdgeInsets.zero,
              onTap: () => context.push(Routes.filmOf(film.id)),
              leading: _Poster(path: film.posterPath),
              title: Text(film.title),
              subtitle: Text(
                [
                  if (film.releaseYear != null) '${film.releaseYear}',
                  role,
                ].join(' · '),
              ),
              trailing: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  if (watched.contains(film.id)) ...[
                    Icon(
                      Icons.check,
                      size: SolarisSpacing.s4,
                      color: palette.successText,
                    ),
                    const SizedBox(width: SolarisSpacing.s1),
                    Text(
                      'Watched',
                      style: Theme.of(context).textTheme.labelMedium
                          ?.copyWith(color: palette.successText),
                    ),
                  ],
                  Icon(Icons.chevron_right, color: palette.textTertiary),
                ],
              ),
            ),
          ),
      ],
    );
  }
}

class _Poster extends StatelessWidget {
  const _Poster({required this.path});

  final String? path;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final url = tmdbImage(path, 'w185');
    final placeholder = ColoredBox(
      color: palette.surface2,
      child: Icon(Icons.movie_outlined, color: palette.textTertiary),
    );
    return ClipRRect(
      borderRadius: BorderRadius.circular(SolarisRadius.poster),
      child: SizedBox(
        width: SolarisSize.posterSWidth / 1.5,
        height: SolarisSize.posterSWidth / 1.5 / SolarisSize.posterRatio,
        child: url == null
            ? placeholder
            : Image.network(
                url,
                fit: BoxFit.cover,
                errorBuilder: (context, error, stack) => placeholder,
              ),
      ),
    );
  }
}
