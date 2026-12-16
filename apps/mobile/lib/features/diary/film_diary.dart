import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/session/session_controller.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../profile/add_to_list_sheet.dart';
import 'film_actions.dart';
import 'film_reviews.dart';

/// The diary parts of the film page (M-FILM-01, WBS-8.3), as slots for the catalog's
/// `FilmScreen`: [FilmDiaryActions] under the film's facts and [FilmDiaryReviews] near the end.
/// [FilmDiaryScope] above both loads them again after the viewer logs the film, since the log
/// may change their rating and add a review.
class FilmDiaryScope extends StatefulWidget {
  const FilmDiaryScope({super.key, required this.child});

  final Widget child;

  @override
  State<FilmDiaryScope> createState() => _FilmDiaryScopeState();
}

class _FilmDiaryScopeState extends State<FilmDiaryScope> {
  int _version = 0;

  @override
  Widget build(BuildContext context) => _FilmDiaryVersion(
    version: _version,
    reload: () => setState(() => _version++),
    child: widget.child,
  );
}

class _FilmDiaryVersion extends InheritedWidget {
  const _FilmDiaryVersion({
    required this.version,
    required this.reload,
    required super.child,
  });

  final int version;
  final VoidCallback reload;

  static _FilmDiaryVersion? of(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<_FilmDiaryVersion>();

  @override
  bool updateShouldNotify(_FilmDiaryVersion old) => version != old.version;
}

/// The signed-in viewer's rating and watchlist button (FR-08.2, FR-08.6) and "Log this film",
/// which opens Log a film (M-DIARY-01) with the film chosen, and "Add to list" (M-LISTS-01). Nothing without a session. A film
/// that is not released yet cannot be logged or rated: it has only the watchlist.
class FilmDiaryActions extends StatelessWidget {
  const FilmDiaryActions({
    super.key,
    required this.film,
    this.unreleased = false,
  });

  /// The Log button's test id.
  static const logId = '${ScreenIds.film}.log-film';

  final FilmInfoDto film;
  final bool unreleased;

  Future<void> _log(BuildContext context) async {
    final scope = _FilmDiaryVersion.of(context);
    final logged = await context.push<bool>(
      Routes.logFilm,
      extra: FilmCardDto(
        id: film.id,
        title: film.title,
        originalTitle: film.originalTitle,
        releaseYear: film.releaseYear,
        posterPath: film.posterPath,
        genres: film.genres,
      ),
    );
    if (logged == true) scope?.reload();
  }

  @override
  Widget build(BuildContext context) {
    final session = AppScope.of(context).session;
    return ListenableBuilder(
      listenable: session,
      builder: (context, _) {
        if (session.status != SessionStatus.signedIn) {
          return const SizedBox.shrink();
        }
        final version = _FilmDiaryVersion.of(context)?.version ?? 0;
        if (unreleased) {
          return Padding(
            padding: const EdgeInsets.only(top: SolarisSpacing.s4),
            child: FilmActions(filmId: film.id, unreleased: true),
          );
        }
        return Padding(
          padding: const EdgeInsets.only(top: SolarisSpacing.s4),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              TestId(
                logId,
                child: FilledButton.icon(
                  onPressed: () => _log(context),
                  icon: const Icon(Icons.add),
                  label: const Text('Log this film'),
                ),
              ),
              const SizedBox(height: SolarisSpacing.s3),
              FilmActions(key: ValueKey(version), filmId: film.id),
              const SizedBox(height: SolarisSpacing.s2),
              Text(
                'The rating above is your current one. Each diary entry keeps the rating you '
                'gave that time.',
                textAlign: TextAlign.center,
                style: Theme.of(context).textTheme.bodySmall
                    ?.copyWith(color: context.palette.textSecondary),
              ),
              const SizedBox(height: SolarisSpacing.s3),
              AddToListButton(filmId: film.id),
            ],
          ),
        );
      },
    );
  }
}

/// The film's Solaris average and reviews for everyone (FR-08.7); an author's name opens their
/// cinema.
class FilmDiaryReviews extends StatelessWidget {
  const FilmDiaryReviews({
    super.key,
    required this.filmId,
    this.unreleased = false,
  });

  final int filmId;
  final bool unreleased;

  @override
  Widget build(BuildContext context) => FilmReviews(
    key: ValueKey(_FilmDiaryVersion.of(context)?.version ?? 0),
    filmId: filmId,
    unreleased: unreleased,
    onOpenCinema: (username) => context.push(Routes.cinema(username)),
  );
}
