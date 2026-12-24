import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/features/discovery/common.dart';

import '../../support/accounts.dart';
import '../../core/live/fake_socket.dart';
import '../../support/app.dart';
import '../screenings/fixtures.dart' as screenings show event;
import 'fixtures.dart';

/// Home, Search, Person and Coming soon after something changed: a write on another screen,
/// time that passed, an answer that failed or came late.
void main() {
  Map<String, Object?> state(
    int id, {
    bool watched = false,
    bool saved = false,
  }) => {
    'film_id': id,
    'rating': null,
    'on_watchlist': saved,
    'viewings': watched ? 1 : 0,
    'watched': watched,
  };

  /// Opens [path]; the handler may answer later.
  Future<TestApp> open(
    WidgetTester tester,
    String path,
    FutureOr<Object?> Function(RequestOptions r) answer, {
    FakeSocket? socket,
  }) async {
    final app = await TestApp.pump(
      tester,
      stored: storedTokens,
      socket: socket,
      handler: (r) async {
        if (r.path == '/api/auth/me') return json(200, meJson());
        final found = await answer(r);
        if (found is ResponseBody) return found;
        return found == null ? apiError(404, 'not_found') : json(200, found);
      },
    );
    await app.go(tester, path);
    return app;
  }

  /// Covers the screen, does [write] there and comes back.
  Future<void> elsewhere(
    WidgetTester tester,
    Finder screen,
    Future<void> Function(AppScope scope) write,
  ) async {
    final context = tester.element(screen);
    final scope = AppScope.of(context);
    unawaited(
      Navigator.of(context)
          .push(MaterialPageRoute<void>(builder: (_) => const Scaffold())),
    );
    await tester.pumpAndSettle();
    unawaited(write(scope));
    await tester.pumpAndSettle();
    Navigator.of(context).pop();
    await tester.pumpAndSettle();
  }

  Future<void> type(WidgetTester tester, String text) async {
    await tester.enterText(byId('M-SEARCH-02.field'), text);
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pumpAndSettle();
  }

  Map<String, Object?> page(
    List<Map<String, Object?>> films, {
    bool more = false,
    int page = 1,
  }) => {'films': films, 'total': films.length, 'has_more': more, 'page': page};

  group('marks after a change on another screen (MCA-008)', () {
    testWidgets('Search', (tester) async {
      var watched = false;
      await open(
        tester,
        Paths.search(),
        (r) => switch ('${r.method} ${r.path}') {
          'GET /api/films' => page([card(27205, 'Inception')]),
          'GET /api/people' => <Object>[],
          'GET /api/profiles/me/films' => {
            'films': [state(27205, watched: watched)],
          },
          'PUT /api/ratings/27205' => () {
            watched = true;
            return noContent();
          }(),
          _ => null,
        },
      );
      await type(tester, 'inc');
      expect(byId('M-SEARCH-02.film.27205.watched'), findsNothing);
      await elsewhere(
        tester,
        byId('M-SEARCH-02'),
        (scope) => scope.api.profile.rate(
          filmId: 27205,
          body: const RateRequest(stars: 4),
        ),
      );
      expect(byId('M-SEARCH-02.film.27205.watched'), findsOneWidget);
    });

    testWidgets('Person', (tester) async {
      var watched = false;
      await open(
        tester,
        Paths.person(525),
        (r) => switch ('${r.method} ${r.path}') {
          'GET /api/people/525' => personPage(),
          'GET /api/profiles/me/films' => {
            'films': [state(27205, watched: watched)],
          },
          'PUT /api/ratings/27205' => () {
            watched = true;
            return noContent();
          }(),
          _ => null,
        },
      );
      expect(byId('M-PERSON-01.watched-count'), findsNothing);
      await elsewhere(
        tester,
        byId('M-PERSON-01'),
        (scope) => scope.api.profile.rate(
          filmId: 27205,
          body: const RateRequest(stars: 4),
        ),
      );
      expect(byId('M-PERSON-01.watched-count'), findsOneWidget);
    });

    testWidgets('Coming soon', (tester) async {
      var saved = true;
      await open(
        tester,
        Paths.soon,
        (r) => switch ('${r.method} ${r.path}') {
          'GET /api/releases/upcoming' => upcoming([
            upcomingFilm(9100001, 'The Lantern Keeper', '2027-01-15'),
          ]),
          'GET /api/profiles/me/films' => {
            'films': [state(9100001, saved: saved)],
          },
          'DELETE /api/watchlist/9100001' => () {
            saved = false;
            return noContent();
          }(),
          _ => null,
        },
      );
      final remove = find.bySemanticsLabel(RegExp('Remove The Lantern'));
      expect(remove, findsOneWidget);
      await elsewhere(
        tester,
        byId('M-SOON-01'),
        (scope) => scope.api.profile.removeFromWatchlist(filmId: 9100001),
      );
      expect(remove, findsNothing);
    });
  });

  group('M-SEARCH-02', () {
    testWidgets('typing while the next page loads does not leave "Load more" '
        'loading for good (MCA-011)', (tester) async {
      final next = Completer<Object?>();
      await open(tester, Paths.search(), (r) {
        if (r.path == '/api/people') return <Object>[];
        if (r.path != '/api/films') return null;
        return r.queryParameters['page'] == 2 && r.queryParameters['q'] == 'inc'
            ? next.future
            : page([card(27205, 'Inception')], more: true);
      });
      await type(tester, 'inc');
      await tester.ensureVisible(byId('M-SEARCH-02.load-more'));
      await tester.tap(byId('M-SEARCH-02.load-more'));
      await tester.pump(const Duration(milliseconds: 50));
      await tester.enterText(byId('M-SEARCH-02.field'), 'ince');
      await tester.pump(const Duration(milliseconds: 400));
      next.complete(page([card(157336, 'Interstellar')], page: 2));
      await tester.pumpAndSettle();
      expect(byId('M-SEARCH-02.load-more'), findsOneWidget);
      expect(byId('M-SEARCH-02.film.157336'), findsNothing);
    });

    testWidgets('"Nothing for" comes only after a search that found nothing '
        '(MCA-022)', (tester) async {
      await open(
        tester,
        Paths.search(),
        (r) => switch (r.path) {
          '/api/films' => page([]),
          '/api/people' => <Object>[],
          _ => null,
        },
      );
      await tester.enterText(byId('M-SEARCH-02.field'), 'i');
      await tester.pump(const Duration(milliseconds: 100));
      expect(byId('M-SEARCH-02.no-results'), findsNothing);
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();
      expect(byId('M-SEARCH-02.no-results'), findsOneWidget);
      await tester.enterText(byId('M-SEARCH-02.field'), 'in');
      await tester.pump(const Duration(milliseconds: 100));
      expect(byId('M-SEARCH-02.no-results'), findsNothing);
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();
    });

    testWidgets('genres that failed say so in the filters and load again '
        '(MCA-038)', (tester) async {
      var broken = true;
      await open(
        tester,
        Paths.search(),
        (r) => r.path == '/api/genres' && !broken
            ? [
                for (var i = 1; i <= 10; i++) {'id': i, 'name': 'Genre $i'},
              ]
            : null,
      );
      await tester.tap(byId('M-SEARCH-02.filters'));
      await tester.pumpAndSettle();
      expect(byId('M-SEARCH-01.genres.error'), findsOneWidget);
      broken = false;
      await tester.tap(find.text('Try again'));
      await tester.pumpAndSettle();
      expect(byId('M-SEARCH-01.genres.error'), findsNothing);
      // Eight first, so that the year, director and actor are in reach (MOB-010).
      expect(byId('M-SEARCH-01.genre.8'), findsOneWidget);
      expect(byId('M-SEARCH-01.genre.9'), findsNothing);
      await tapVisible(tester, byId('M-SEARCH-01.all-genres'));
      expect(byId('M-SEARCH-01.genre.10'), findsOneWidget);
    });

    testWidgets('the keyboard stays closed after the filters (MOB-017)', (
      tester,
    ) async {
      await open(tester, Paths.search(), (r) => null);
      await tester.tap(byId('M-SEARCH-02.field'));
      await tester.pumpAndSettle();
      expect(tester.testTextInput.isVisible, isTrue);
      await tester.tap(byId('M-SEARCH-02.filters'));
      await tester.pumpAndSettle();
      await tapVisible(tester, byId('M-SEARCH-01.show'));
      expect(tester.testTextInput.isVisible, isFalse);
    });
  });

  testWidgets('Read more is there whenever three lines are too few (MCA-045)', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    // Under 160 characters, five lines.
    await open(
      tester,
      Paths.person(525),
      (r) => r.path == '/api/people/525'
          ? personPage(biography: 'One.\nTwo.\nThree.\nFour.\nFive.')
          : null,
    );
    await tapVisible(tester, byId('M-PERSON-01.read-more'));
    expect(find.text('Show less'), findsOneWidget);
  });

  group('M-SOON-01', () {
    testWidgets('the genres are those of the upcoming films, from their own '
        'route (MCA-043)', (tester) async {
      final app = await open(
        tester,
        Paths.soon,
        (r) => switch (r.path) {
          '/api/releases/upcoming' => upcoming([
            upcomingFilm(1, 'A', '2027-01-15'),
          ], hasMore: true),
          '/api/releases/upcoming/genres' => [
            {'id': 27, 'name': 'Horror'},
          ],
          _ => null,
        },
      );
      expect(byId('M-SOON-01.genre-27'), findsOneWidget);
      expect(app.to('/api/genres'), isEmpty);
    });

    testWidgets('a failed next page is not asked again by every scroll '
        '(MCA-043), and the month at its edge has no count (MCA-036)', (
      tester,
    ) async {
      final app = await open(tester, Paths.soon, (r) {
        if (r.path != '/api/releases/upcoming') return null;
        if (r.queryParameters['page'] == 2) return apiError(500, 'internal');
        return upcoming([
          upcomingFilm(1, 'A', '2027-01-15'),
          for (var i = 2; i < 8; i++) upcomingFilm(i, 'F$i', '2027-02-1$i'),
        ], hasMore: true);
      });
      int nextPages() => app
          .to('/api/releases/upcoming')
          .where((r) => r.queryParameters['page'] == 2)
          .length;
      expect(find.text('1 FILM'), findsOneWidget);
      expect(find.text('6 FILMS'), findsNothing);
      for (var i = 0; i < 6; i++) {
        await tester.drag(vertical, const Offset(0, -500));
        await tester.pumpAndSettle();
      }
      expect(nextPages(), 1);
      await tester.tap(byId('M-SOON-01.load-more'));
      await tester.pumpAndSettle();
      expect(nextPages(), 2);
    });

    testWidgets('a bookmark that is not known says neither (MCA-038); the '
        'dates are Turkish for everyone (MCA-034)', (tester) async {
      await open(
        tester,
        Paths.soon,
        (r) => r.path == '/api/releases/upcoming'
            ? upcoming([upcomingFilm(1, 'A', '2027-01-15')])
            : null,
      );
      expect(find.text('Release dates for Turkey'), findsOneWidget);
      final button = tester.widget<IconButton>(
        find.descendant(
          of: byId('M-SOON-01.film-1.watchlist'),
          matching: find.byType(IconButton),
        ),
      );
      expect(button.onPressed, isNull);
    });

    testWidgets('adding a film says I will be reminded and can be undone '
        '(MOB-041)', (tester) async {
      final app = await open(
        tester,
        Paths.soon,
        (r) => switch (r.path) {
          '/api/releases/upcoming' => upcoming([
            upcomingFilm(1, 'A', '2027-01-15'),
          ]),
          '/api/profiles/me/films' => {
            'films': [state(1)],
          },
          '/api/watchlist/1' => noContent(),
          _ => null,
        },
      );
      await tester.tap(byId('M-SOON-01.film-1.watchlist'));
      await tester.pumpAndSettle();
      expect(
        find.text("Added to your watchlist. We'll remind you on release day."),
        findsOneWidget,
      );
      await tester.tap(find.text('Undo'));
      await tester.pumpAndSettle();
      expect(
        [for (final asked in app.to('/api/watchlist/1')) asked.method],
        ['PUT', 'DELETE'],
      );
      expect(find.text('Removed from your watchlist.'), findsOneWidget);
    });
  });

  testWidgets('M-PERSON-01 Share hands over the page on the web (MOB-043)', (
    tester,
  ) async {
    const channel = MethodChannel('dev.fluttercommunity.plus/share');
    final shared = <Object?>[];
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, (
      call,
    ) async {
      shared.add((call.arguments as Map)['text']);
      return 'done';
    });
    addTearDown(
      () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        channel,
        null,
      ),
    );
    await open(
      tester,
      Paths.person(525),
      (r) => r.path == '/api/people/525' ? personPage() : null,
    );
    await tester.tap(byId('M-PERSON-01.share'));
    await tester.pumpAndSettle();
    expect(shared.single, matches(RegExp(r' on Solaris: http.*/person/525$')));
  });

  group('M-HOME-01', () {
    final start = DateTime(2026, 12, 23, 20);
    late DateTime now;
    setUp(() {
      now = start;
      discoveryClock = () => now;
    });
    tearDown(() => discoveryClock = DateTime.now);

    Map<String, Object?> night({DateTime? deadline}) => {
      'id': 'n-1',
      'room': 'r-1',
      'title': 'Space night',
      'state': 'voting',
      'starts_at': '2027-01-23T18:00:00Z',
      'ends_at': null,
      'voting_deadline': (deadline ?? start.add(const Duration(hours: 1)))
          .toUtc()
          .toIso8601String(),
      'finished_voters': 1,
      'finished_voter_ids': <Object>[],
      'participant_count': 3,
      'participants': <Object>[],
      'candidates': <Object>[],
      'created_by': null,
      'created_by_name': 'deniz',
      'cancelled': null,
      'time_changed': false,
      'winner': null,
      'me': {
        'participant': true,
        'can_manage': false,
        'can_pick': false,
        'can_report': true,
      },
    };

    Object? answer(
      RequestOptions r, {
      Set<String> broken = const {},
      Map<String, Object?>? voting,
      bool saved = false,
    }) => broken.contains(r.path)
        ? apiError(500, 'internal')
        : switch (r.path) {
            '/api/rooms/mine' => <Object>[],
            '/api/movie-nights/mine' => {
              'items': [voting ?? night()],
              'has_more': false,
              'page': 1,
            },
            '/api/film-events/tickets' => <Object>[],
            '/api/matches/requests' => {
              'received': <Object>[],
              'sent': <Object>[],
            },
            '/api/matches/twins' => {
              'status': 'ready',
              'ratings_needed': 0,
              'twins': [
                for (final (i, name) in ['al', 'a_much_longer_name'].indexed)
                  {
                    'user': {'id': 'u-$i', 'username': name, 'verified': false},
                    'match_percent': 90 - i,
                    'shared_favorites': <Object>[],
                    'shared_favorites_count': 0,
                    'relation': 'none',
                  },
              ],
            },
            '/api/recommendations/for-you' => forYou(),
            '/api/releases/upcoming' => upcoming([
              upcomingFilm(9100001, 'The Lantern Keeper', '2027-01-15'),
            ]),
            '/api/profiles/me/films' => {
              'films': [state(9100001, saved: saved)],
            },
            _ => null,
          };

    testWidgets('the film of the day and the vote follow the clock (MCA-018, '
        'MCA-044)', (tester) async {
      final films = [
        for (final (id, title) in [(1, 'Alien'), (2, 'Seven')])
          {'id': id, 'title': title, 'poster_path': null, 'release_year': 1990},
      ];
      final app = await open(
        tester,
        Paths.home,
        (r) => r.path == '/api/recommendations/for-you'
            ? {...forYou(), 'films': films}
            : answer(r),
      );
      String picked() => ['ALIEN', 'SEVEN'].singleWhere(
        (title) => find
            .descendant(of: byId('M-HOME-01.pick'), matching: find.text(title))
            .evaluate()
            .isNotEmpty,
      );
      // The film page fails here: the minutes of the day do not ask for it again.
      int pages() =>
          app.to('/api/films/1').length + app.to('/api/films/2').length;
      final today = picked();
      now = start.add(const Duration(minutes: 5));
      await tester.pump(const Duration(minutes: 1));
      await tester.pump(const Duration(minutes: 1));
      expect(picked(), today);
      expect(pages(), 1);
      expect(byId('M-HOME-01.night.n-1.vote'), findsOneWidget);
      now = start.add(const Duration(hours: 5));
      await tester.pump(const Duration(minutes: 1));
      expect(picked(), isNot(today));
      expect(pages(), 2);
      expect(byId('M-HOME-01.night.n-1.vote'), findsNothing);
      expect(find.textContaining('Voting has closed.'), findsOneWidget);
    });

    testWidgets('a vote says when it closes, with the date when it is not '
        'this week (MOB-008)', (tester) async {
      await open(tester, Paths.home, answer);
      expect(find.text('VOTE NOW · CLOSES WED 21:00'), findsOneWidget);
    });

    testWidgets('a ticket a month away names the month (MOB-034)', (
      tester,
    ) async {
      final at = DateTime(2027, 1, 23, 6);
      await open(
        tester,
        Paths.home,
        (r) => r.path == '/api/film-events/tickets'
            ? [screenings.event(startsAt: at.toUtc().toIso8601String())]
            : answer(r),
      );
      expect(find.textContaining('JAN 06:00'), findsOneWidget);
    });

    testWidgets('... a month away', (tester) async {
      await open(
        tester,
        Paths.home,
        (r) => answer(r, voting: night(deadline: DateTime(2027, 1, 22, 7))),
      );
      expect(find.text('VOTE NOW · CLOSES FRI 22 JAN 07:00'), findsOneWidget);
    });

    testWidgets('a night that goes live says so while Home is open (MOB-047)', (
      tester,
    ) async {
      var mine = night();
      final socket = FakeSocket();
      final app = await open(
        tester,
        Paths.home,
        (r) => answer(r, voting: mine),
        socket: socket,
      );
      expect(find.textContaining('VOTE NOW'), findsOneWidget);
      final reads = app.to('/api/movie-nights/mine').length;
      mine = {...night(), 'state': 'live', 'starts_at': '2026-12-23T17:00:00Z'};
      for (var i = 0; i < 3; i++) {
        socket.say('{"type":"screenings.night_updated","data":{"id":"n-1"}}');
      }
      await tester.pumpAndSettle();
      await tester.pump(const Duration(seconds: 1));
      await tester.pumpAndSettle();
      expect(find.textContaining('VOTE NOW'), findsNothing);
      expect(find.text('NOW PLAYING'), findsOneWidget);
      expect(app.to('/api/movie-nights/mine'), hasLength(reads + 1));
      // The connection closes a second after its last listener.
      await tester.pumpWidget(const SizedBox());
      await tester.pump(const Duration(seconds: 1));
    });

    testWidgets('a part that fails is named, with Try again (MCA-017)', (
      tester,
    ) async {
      var broken = {'/api/matches/twins'};
      await open(tester, Paths.home, (r) => answer(r, broken: broken));
      expect(byId('M-HOME-01.error'), findsOneWidget);
      expect(findText('Film twins'), findsOneWidget);
      broken = {};
      await tapVisible(
        tester,
        find.descendant(
          of: byId('M-HOME-01.error'),
          matching: find.text('Try again'),
        ),
      );
      expect(byId('M-HOME-01.error'), findsNothing);
      expect(byId('M-HOME-01.twins'), findsOneWidget);
    });

    testWidgets('For you and Coming soon carry their labels (MOB-007, '
        'MCA-048)', (tester) async {
      await open(tester, Paths.home, (r) => answer(r, saved: true));
      expect(find.text('Not watched yet'), findsOneWidget);
      expect(find.text('Turkish dates'), findsOneWidget);
      expect(
        tester
            .widget<PosterCard>(
              find.byWidgetPredicate(
                (w) => w is PosterCard && w.id == 'M-HOME-01.for-you.27205',
              ),
            )
            .overlayLabel,
        'FOR YOU 4.2★',
      );
      expect(
        find.bySemanticsLabel(RegExp('on your watchlist')),
        findsOneWidget,
      );
    });

    testWidgets('the match badges of film twins stand in one column '
        '(MOB-005)', (tester) async {
      await open(tester, Paths.home, answer);
      final badges = find.descendant(
        of: byId('M-HOME-01.twins'),
        matching: find.byType(MatchBadge),
      );
      expect(badges, findsNWidgets(2));
      expect(
        tester.getTopRight(badges.first).dx,
        moreOrLessEquals(tester.getTopRight(badges.last).dx),
      );
    });
  });
}
