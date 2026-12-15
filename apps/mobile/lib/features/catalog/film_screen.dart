import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/session_controller.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../account/account_parts.dart';
import '../diary/film_diary.dart';
import '../home/film_also_liked_shelf.dart';
import '../system/not_found_screen.dart';
import 'coming_soon_screen.dart' show ReleaseDay;
import 'parts.dart';
import 'tmdb.dart';

/// Opens a link outside the app. The default opens the platform's app when it handles the
/// link (universal and app links), and the browser otherwise (FR-05.9).
typedef OpenLink = Future<bool> Function(Uri uri);

Future<bool> openExternally(Uri uri) =>
    launchUrl(uri, mode: LaunchMode.externalApplication);

/// M-FILM-01: the film page (FR-05.3, FR-05.7, FR-05.9, FR-05.11, FR-05.14, UC-05.1). The film,
/// its facts, director, genres, overview and cast, "Where to watch" in the account's country
/// (FR-05.10) with one row per platform, "People who liked this also liked" (FR-10.2) and the TMDB attribution.
class FilmScreen extends StatefulWidget {
  const FilmScreen({
    super.key,
    required this.id,
    this.openLink = openExternally,
  });

  /// The address segment; only a positive number is a film id.
  final String id;
  final OpenLink openLink;

  @override
  State<FilmScreen> createState() => _FilmScreenState();
}

enum _Status { loading, ok, notFound, error }

class _FilmScreenState extends State<FilmScreen> {
  _Status _status = _Status.loading;
  FilmPageDto? _page;
  int? _filmId;
  SessionController? _session;

  /// The country the shown film was asked for; `null` is the API's default, Turkey.
  String? _country;

  @override
  void initState() {
    super.initState();
    _filmId = parseTmdbId(widget.id);
    if (_filmId == null) _status = _Status.notFound;
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final session = AppScope.of(context).session;
    if (session == _session) return;
    _session?.removeListener(_countryChanged);
    _session = session..addListener(_countryChanged);
    if (_filmId != null) _load();
  }

  @override
  void dispose() {
    _session?.removeListener(_countryChanged);
    super.dispose();
  }

  /// The region was changed while this page is open: its platforms are asked for again.
  void _countryChanged() {
    final country = _session?.me?.country;
    if (_status == _Status.ok && country != null && country != _country) {
      _load();
    }
  }

  Future<void> _load() async {
    final scope = AppScope.of(context);
    setState(() => _status = _Status.loading);
    // After an app restart the account is not known yet. Without it the page shows Turkey.
    if (scope.session.status == SessionStatus.signedIn &&
        scope.session.me == null) {
      await loadMe(context);
      if (!mounted) return;
    }
    _country = scope.session.me?.country;
    try {
      final page = await scope.api.catalog.film(
        id: _filmId!,
        country: _country,
      );
      if (!mounted) return;
      setState(() {
        _page = page;
        _status = _Status.ok;
      });
    } on DioException catch (error) {
      if (!mounted) return;
      final status = ApiError.from(error).status;
      setState(
        () => _status = status == 404 ? _Status.notFound : _Status.error,
      );
    }
  }

  @override
  Widget build(BuildContext context) => switch (_status) {
    _Status.notFound => const NotFoundScreen(),
    _Status.loading => TestId(
      ScreenIds.film,
      child: Scaffold(
        appBar: AppBar(),
        body: const Center(child: CircularProgressIndicator()),
      ),
    ),
    _Status.error => TestId(
      ScreenIds.film,
      child: Scaffold(
        appBar: AppBar(),
        body: LoadFailed(screenId: ScreenIds.film, retry: _load),
      ),
    ),
    _Status.ok => TestId(
      ScreenIds.film,
      child: FilmDiaryScope(
        child: _Film(page: _page!, openLink: widget.openLink),
      ),
    ),
  };
}

class _Film extends StatelessWidget {
  const _Film({required this.page, required this.openLink});

  final FilmPageDto page;
  final OpenLink openLink;

  @override
  Widget build(BuildContext context) {
    final film = page.film;
    final details = page.details;
    final unreleased = page.upcoming?.released == false;
    final text = Theme.of(context).textTheme;
    final palette = context.palette;

    final facts = [
      if (film.releaseYear != null) '${film.releaseYear}',
      if (film.runtimeMinutes != null) formatRuntime(film.runtimeMinutes!),
    ].join(' · ');

    return Scaffold(
      body: CustomScrollView(
        slivers: [
          SliverAppBar(
            pinned: true,
            // Without a backdrop the poster follows the bar, with no empty band between.
            expandedHeight: details?.backdropPath == null ? null : 200,
            flexibleSpace: details?.backdropPath == null
                ? null
                : FlexibleSpaceBar(
                    background: _Backdrop(path: details?.backdropPath),
                  ),
          ),
          SliverPadding(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            sliver: SliverList.list(
              children: [
                Row(
                  crossAxisAlignment: CrossAxisAlignment.end,
                  children: [
                    _Poster(film: film),
                    const SizedBox(width: SolarisSpacing.s4),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          TestId(
                            '${ScreenIds.film}.title',
                            child: Text(
                              film.title.toUpperCase(),
                              style: SolarisText.displayM.copyWith(
                                color: palette.textPrimary,
                              ),
                            ),
                          ),
                          if (facts.isNotEmpty)
                            TestId(
                              '${ScreenIds.film}.facts',
                              child: Text(
                                facts,
                                style: SolarisText.monoS.copyWith(
                                  color: palette.textSecondary,
                                ),
                              ),
                            ),
                          if (film.directors.isNotEmpty) ...[
                            const SizedBox(height: SolarisSpacing.s1),
                            // Each director is its own text, so it can link to their
                            // person page (M-PERSON-01) when that screen lands.
                            Wrap(
                              children: [
                                Text(
                                  'Directed by ',
                                  style: text.bodyMedium?.copyWith(
                                    color: palette.textSecondary,
                                  ),
                                ),
                                for (final (i, d)
                                    in film.directors.indexed) ...[
                                  if (i > 0) Text(', ', style: text.bodyMedium),
                                  TestId(
                                    '${ScreenIds.film}.director.${d.id}',
                                    child: GestureDetector(
                                      onTap: () =>
                                          context.push(Routes.personOf(d.id)),
                                      child: Text(
                                        d.name,
                                        style: text.bodyMedium?.copyWith(
                                          color: palette.accentText,
                                          fontWeight:
                                              SolarisFontWeights.semibold,
                                        ),
                                      ),
                                    ),
                                  ),
                                ],
                              ],
                            ),
                          ],
                        ],
                      ),
                    ),
                  ],
                ),
                // Log this film, the viewer's rating and watchlist (diary, WBS-8.3), near the top.
                if (page.upcoming case final upcoming?)
                  _ReleaseBanner(upcoming: upcoming),
                FilmDiaryActions(film: film, unreleased: unreleased),
                if (film.originalTitle.isNotEmpty &&
                    film.originalTitle != film.title) ...[
                  const SizedBox(height: SolarisSpacing.s3),
                  Text(
                    film.originalTitle,
                    style: text.bodyMedium?.copyWith(
                      color: palette.textSecondary,
                    ),
                  ),
                ],
                if (film.genres.isNotEmpty) ...[
                  const SizedBox(height: SolarisSpacing.s3),
                  Wrap(
                    spacing: SolarisSpacing.s2,
                    runSpacing: SolarisSpacing.s2,
                    children: [
                      for (final genre in film.genres) Chip(label: Text(genre)),
                    ],
                  ),
                ],
                const SizedBox(height: SolarisSpacing.s4),
                if (details == null)
                  Container(
                    padding: const EdgeInsets.all(SolarisSpacing.s4),
                    decoration: BoxDecoration(
                      color: palette.surface1,
                      borderRadius: BorderRadius.circular(SolarisRadius.m),
                    ),
                    child: Text(
                      "The overview, cast and where to watch can't be loaded right now. Try again later.",
                      style: text.bodyMedium?.copyWith(
                        color: palette.textSecondary,
                      ),
                    ),
                  )
                else ...[
                  if (details.overview.isNotEmpty)
                    TestId(
                      '${ScreenIds.film}.overview',
                      child: Text(details.overview, style: text.bodyLarge),
                    ),
                  if (details.platforms.isNotEmpty) ...[
                    const SizedBox(height: SolarisSpacing.s6),
                    _WhereToWatch(
                      platforms: details.platforms,
                      openLink: openLink,
                    ),
                  ],
                  if (details.cast.isNotEmpty) ...[
                    const SizedBox(height: SolarisSpacing.s6),
                    _Cast(cast: details.cast),
                  ],
                ],
                // The Solaris average and the reviews (diary, FR-08.7).
                const SizedBox(height: SolarisSpacing.s6),
                FilmDiaryReviews(filmId: film.id, unreleased: unreleased),
              ],
            ),
          ),
          // "People who liked this also liked" (FR-10.2): full width, so its row scrolls to the
          // screen's edges as on Home. It loads on its own and takes no space while loading,
          // empty or failed.
          SliverToBoxAdapter(child: FilmAlsoLikedShelf(filmId: film.id)),
          // Last on the page: the shelf's posters and titles come from TMDB too (FR-05.3).
          SliverPadding(
            padding: const EdgeInsets.fromLTRB(
              SolarisSpacing.s4,
              SolarisSpacing.s4,
              SolarisSpacing.s4,
              SolarisSpacing.s4 + SolarisSpacing.s8,
            ),
            sliver: const SliverToBoxAdapter(
              child: TmdbAttribution(screenId: ScreenIds.film),
            ),
          ),
        ],
      ),
    );
  }
}

/// When a film that is still to come is released (M-FILM-01.upcoming), in Turkey if that date is
/// known.
class _ReleaseBanner extends StatelessWidget {
  const _ReleaseBanner({required this.upcoming});

  final UpcomingReleaseDto upcoming;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final date =
        ReleaseDay.parse(upcoming.releaseDate)?.fullWithWeekday ??
        upcoming.releaseDate;
    return Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s4),
      child: TestId(
        '${ScreenIds.film}.release',
        child: Container(
          padding: const EdgeInsets.all(SolarisSpacing.s3),
          decoration: BoxDecoration(
            color: scheme.primaryContainer,
            borderRadius: BorderRadius.circular(SolarisRadius.m),
          ),
          child: Row(
            children: [
              Icon(Icons.event_outlined, color: scheme.onPrimaryContainer),
              const SizedBox(width: SolarisSpacing.s3),
              Expanded(
                child: Text(
                  upcoming.turkishDate
                      ? 'Releases in Turkey on $date'
                      : 'Releases on $date · worldwide date',
                  style: Theme.of(context).textTheme.titleSmall
                      ?.copyWith(color: scheme.onPrimaryContainer),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _Backdrop extends StatelessWidget {
  const _Backdrop({required this.path});

  final String? path;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final url = tmdbImage(path, 'w780');
    return Stack(
      fit: StackFit.expand,
      children: [
        ColoredBox(color: palette.surface1),
        if (url != null)
          Image.network(
            url,
            fit: BoxFit.cover,
            errorBuilder: (context, error, stack) => const SizedBox.shrink(),
          ),
        DecoratedBox(
          decoration: BoxDecoration(
            gradient: LinearGradient(
              begin: Alignment.topCenter,
              end: Alignment.bottomCenter,
              colors: [palette.scrimDefault, palette.surface0],
            ),
          ),
        ),
      ],
    );
  }
}

class _Poster extends StatelessWidget {
  const _Poster({required this.film});

  final FilmInfoDto film;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final url = tmdbImage(film.posterPath, 'w342');
    final placeholder = Container(
      color: palette.surface2,
      alignment: Alignment.center,
      padding: const EdgeInsets.all(SolarisSpacing.s2),
      child: Icon(Icons.movie_outlined, color: palette.textTertiary),
    );
    return Semantics(
      label: '${film.title} poster',
      image: true,
      child: ClipRRect(
        borderRadius: BorderRadius.circular(SolarisRadius.poster),
        child: SizedBox(
          width: SolarisSize.posterLWidth,
          child: AspectRatio(
            aspectRatio: SolarisSize.posterRatio,
            child: url == null
                ? placeholder
                : Image.network(
                    url,
                    fit: BoxFit.cover,
                    errorBuilder: (context, error, stack) => placeholder,
                  ),
          ),
        ),
      ),
    );
  }
}

/// "Where to watch" in the account's country, with a link to change it (FR-05.10): one row per
/// platform, opening its search (FR-05.7, FR-05.9).
class _WhereToWatch extends StatelessWidget {
  const _WhereToWatch({required this.platforms, required this.openLink});

  final List<PlatformDto> platforms;
  final OpenLink openLink;

  @override
  Widget build(BuildContext context) {
    final session = AppScope.of(context).session;
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    return TestId(
      '${ScreenIds.film}.where-to-watch',
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Expanded(
                child: Text(
                  'WHERE TO WATCH',
                  style: SolarisText.displayS.copyWith(
                    color: palette.textPrimary,
                  ),
                ),
              ),
              Text(
                countryName(session.me?.country ?? 'TR'),
                style: text.bodyMedium?.copyWith(color: palette.textSecondary),
              ),
              if (session.status == SessionStatus.signedIn)
                TestId(
                  '${ScreenIds.film}.change-country',
                  child: TextButton(
                    onPressed: () => context.push(Routes.region),
                    child: const Text('Change'),
                  ),
                ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s2),
          for (final platform in platforms)
            TestId(
              '${ScreenIds.film}.platform.${platform.key.replaceAll('_', '-')}',
              child: ListTile(
                contentPadding: EdgeInsets.zero,
                leading: _PlatformBadge(name: platform.name),
                title: Text(platform.name),
                subtitle: Text('Opens in ${platform.name}'),
                trailing: Icon(Icons.open_in_new, color: palette.textSecondary),
                onTap: () => openLink(Uri.parse(platform.searchUrl)),
              ),
            ),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            'Where to watch data by JustWatch',
            style: SolarisText.monoS.copyWith(color: palette.textTertiary),
          ),
        ],
      ),
    );
  }
}

/// A placeholder badge until the platforms' own logos are added (design README: logos come
/// from the providers).
class _PlatformBadge extends StatelessWidget {
  const _PlatformBadge({required this.name});

  final String name;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return ExcludeSemantics(
      child: Container(
        width: SolarisSize.avatarM,
        height: SolarisSize.avatarM,
        alignment: Alignment.center,
        decoration: BoxDecoration(
          color: palette.surface2,
          borderRadius: BorderRadius.circular(SolarisRadius.s),
          border: Border.all(color: palette.outlineSubtle),
        ),
        child: Text(
          name.characters.first,
          style: SolarisText.labelL.copyWith(color: palette.textPrimary),
        ),
      ),
    );
  }
}

class _Cast extends StatelessWidget {
  const _Cast({required this.cast});

  final List<CastMemberDto> cast;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          'CAST',
          style: SolarisText.displayS.copyWith(color: palette.textPrimary),
        ),
        const SizedBox(height: SolarisSpacing.s3),
        SizedBox(
          height: 160,
          child: ListView.separated(
            scrollDirection: Axis.horizontal,
            itemCount: cast.length,
            separatorBuilder: (context, index) =>
                const SizedBox(width: SolarisSpacing.s3),
            itemBuilder: (context, index) {
              final member = cast[index];
              final url = tmdbImage(member.profilePath, 'w185');
              return TestId(
                '${ScreenIds.film}.cast.${member.id}',
                child: InkWell(
                  onTap: () => context.push(Routes.personOf(member.id)),
                  child: SizedBox(
                    width: SolarisSize.posterMWidth - SolarisSpacing.s6,
                    child: Column(
                      children: [
                        CircleAvatar(
                          radius: SolarisSize.avatarL / 2,
                          backgroundColor: palette.surface2,
                          foregroundImage: url == null
                              ? null
                              : NetworkImage(url),
                          onForegroundImageError: url == null
                              ? null
                              : (_, _) {},
                          child: Icon(
                            Icons.person,
                            color: palette.textTertiary,
                          ),
                        ),
                        const SizedBox(height: SolarisSpacing.s2),
                        Text(
                          member.name,
                          textAlign: TextAlign.center,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          style: text.labelLarge,
                        ),
                        if (member.character != null)
                          Text(
                            member.character!,
                            textAlign: TextAlign.center,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: text.bodySmall?.copyWith(
                              color: palette.textSecondary,
                            ),
                          ),
                      ],
                    ),
                  ),
                ),
              );
            },
          ),
        ),
      ],
    );
  }
}
