import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/features/discovery/home_pick.dart';

import '../../support/app.dart';
import '../../support/photo.dart';
import 'fixtures.dart';

Map<String, Object?> _home(
  RequestOptions request, {
  Map<String, Object?>? recs,
  bool rooms = true,
}) => {
  'GET /api/rooms/mine': rooms
      ? [
          {
            'id': 'r-1',
            'kind': 'public',
            'name': 'Slow Cinema Club',
            'members': 7,
            'other': null,
            'role': 'member',
            'unread': 0,
            'muted': false,
          },
        ]
      : <Object>[],
  'GET /api/rooms/r-1/movie-nights': {
    'items': [
      {
        'id': 'n-1',
        'room': 'r-1',
        'title': 'Sunday double feature?',
        'state': 'voting',
        'starts_at': '2026-11-15T18:00:00Z',
        'ends_at': null,
        'voting_deadline': '2026-11-15T16:00:00Z',
        'finished_voters': 6,
        'finished_voter_ids': <Object>[],
        'participant_count': 7,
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
      },
    ],
    'has_more': false,
    'page': 1,
  },
  'GET /api/film-events/tickets': <Object>[],
  'GET /api/matches/requests': {
    'received': [
      {
        'sent_at': '2026-11-13T10:00:00Z',
        'user': {'id': 'u-2', 'username': 'deniz', 'verified': false},
      },
    ],
    'sent': <Object>[],
  },
  'GET /api/matches/twins': {
    'status': 'ready',
    'ratings_needed': 0,
    'twins': <Object>[],
  },
  'GET /api/recommendations/for-you': recs ?? forYou(),
  'GET /api/releases/upcoming': upcoming([
    upcomingFilm(9100001, 'The Lantern Keeper', '2026-11-27'),
  ]),
};

void main() {
  testWidgets('M-HOME-01 shows the pick of the day and every section', (
    tester,
  ) async {
    await openAt(tester, Paths.home, (r) => _home(r));
    expect(byId(ScreenIds.home), findsOneWidget);
    expect(byId('M-HOME-01.bell'), findsOneWidget);
    expect(byId('M-HOME-01.film-twins'), findsOneWidget);
    expect(find.textContaining('WELCOME BACK'), findsNothing);
    expect(byId('M-HOME-01.pick'), findsOneWidget);
    expect(byId('M-HOME-01.nights'), findsOneWidget);
    expect(find.text('Sunday double feature?'), findsOneWidget);
    expect(byId('M-HOME-01.match-requests'), findsOneWidget);
    expect(find.text('1 match request'), findsOneWidget);
    await tester.scrollUntilVisible(
      byId('M-HOME-01.coming-soon'),
      300,
      scrollable: vertical,
    );
    expect(byId('M-HOME-01.for-you'), findsOneWidget);
    expect(byId('M-HOME-01.for-you.hint'), findsNothing);
    expect(byId('M-HOME-01.coming-soon'), findsOneWidget);
  });

  group("M-HOME-01.pick · today's pick", () {
    test('is another film every day, the same all day', () {
      const films = ['a', 'b', 'c'];
      String? at(int day, int hour) =>
          pickOfDay(films, DateTime(2026, 11, day, hour));
      expect(at(14, 1), at(14, 23));
      expect({at(14, 9), at(15, 9), at(16, 9)}, films.toSet());
      expect(at(17, 9), at(14, 9));
      // The web's test has the same day: 14 November 2026 is day 20771.
      expect(at(14, 9), films[20771 % 3]);
      expect(pickOfDay(<String>[], DateTime(2026)), isNull);
    });

    testWidgets('shows director and runtime, and saves to the watchlist', (
      tester,
    ) async {
      final app = await openAt(
        tester,
        Paths.home,
        (r) => {
          ..._home(r),
          'GET /api/films/27205': filmPage(),
          'PUT /api/watchlist/27205': noContent(),
        },
      );
      final pick = byId('M-HOME-01.pick');
      Finder inPick(Finder what) => find.descendant(of: pick, matching: what);
      expect(inPick(find.text("TODAY'S PICK FOR YOU")), findsOneWidget);
      expect(
        inPick(find.text('2010 · Christopher Nolan · 148 min')),
        findsOneWidget,
      );
      expect(app.to('/api/films/27205'), hasLength(1));
      await tester.tap(byId('M-HOME-01.pick.watchlist'));
      await tester.pumpAndSettle();
      expect(app.to('/api/watchlist/27205'), hasLength(1));
      expect(inPick(find.text('On watchlist')), findsOneWidget);
      expect(find.text('Added to your watchlist'), findsOneWidget);
      await tester.tap(byId('M-HOME-01.pick.film'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.film), findsOneWidget);
    });

    testWidgets('a popular film is not called a pick for me', (tester) async {
      await openAt(
        tester,
        Paths.home,
        (r) => _home(r, recs: forYou(source: 'popular', ratings: 3)),
      );
      expect(find.text("TODAY'S PICK"), findsOneWidget);
    });
  });

  group('M-HOME-01.nights · posters', () {
    Map<String, Object?> film(int id) => {
      'id': id,
      'title': 'Film $id',
      'original_title': 'Film $id',
      'poster_path': '/$id.jpg',
      'release_year': 2000,
      'runtime_minutes': 100,
      'directors': <Object>[],
      'platforms': <Object>[],
    };
    final candidates = [
      for (var id = 1; id <= 4; id++) {'film': film(id), 'source': 'suggested'},
    ];
    Future<List<String>> posters(
      WidgetTester tester,
      Map<String, Object?> change,
    ) async {
      await openAt(tester, Paths.home, (r) {
        final answers = _home(r);
        final page =
            answers['GET /api/rooms/r-1/movie-nights']! as Map<String, Object?>;
        final night = (page['items']! as List).single as Map<String, Object?>;
        night.addAll({'candidates': candidates, ...change});
        return answers;
      });
      return [
        for (final image in tester.widgetList<Image>(
          find.descendant(
            of: byId('M-HOME-01.nights'),
            matching: find.byType(Image),
          ),
        ))
          (image.image as NetworkImage).url.split('/').last,
      ]..sort();
    }

    testWidgets('a vote shows its first films', (tester) async {
      expect(await posters(tester, {}), ['1.jpg', '2.jpg', '3.jpg']);
    });

    testWidgets('a decided night shows only its film', (tester) async {
      expect(await posters(tester, {'state': 'scheduled', 'winner': film(4)}), [
        '4.jpg',
      ]);
    });
  });

  testWidgets('a ticket has the poster of its film on every day (FR-14.4)', (
    tester,
  ) async {
    await openAt(tester, Paths.home, (r) {
      return {
        ..._home(r),
        'GET /api/film-events/tickets': [
          {
            'id': 'e-1',
            'room': 'r-1',
            'film': {
              'id': 5,
              'title': 'Kairo',
              'original_title': 'Kairo',
              'poster_path': '/kairo.jpg',
              'directors': <Object>[],
              'platforms': <Object>[],
            },
            'starts_at': DateTime.now()
                .add(const Duration(days: 5))
                .toUtc()
                .toIso8601String(),
            'venue_name': 'Kadikoy',
            'venue_address': 'Moda',
            'ticket_url': null,
            'cancelled': null,
            'changed': false,
            'created_by': null,
            'created_by_name': 'deniz',
            'going': <Object>[],
            'going_count': 1,
            'me': {
              'can_edit_texts': false,
              'can_manage': false,
              'can_report': false,
              'going': true,
              'has_ticket': true,
            },
          },
        ],
      };
    });
    final posters = tester.widgetList<PosterImage>(
      find.descendant(
        of: find.byType(TicketCard),
        matching: find.byType(PosterImage),
      ),
    );
    expect(posters.single.posterUrl, endsWith('/w154/kairo.jpg'));
  });

  testWidgets('Coming soon leaves out films For you already shows (UI-118)', (
    tester,
  ) async {
    await openAt(
      tester,
      Paths.home,
      (r) => {
        ..._home(r),
        'GET /api/releases/upcoming': upcoming([
          upcomingFilm(27205, 'Inception', '2026-11-20'),
          upcomingFilm(9100001, 'The Lantern Keeper', '2026-11-27'),
        ]),
      },
    );
    await tester.scrollUntilVisible(
      byId('M-HOME-01.coming-soon'),
      300,
      scrollable: vertical,
    );
    expect(byId('M-HOME-01.for-you.27205'), findsOneWidget);
    expect(byId('M-HOME-01.coming-soon.27205'), findsNothing);
    expect(byId('M-HOME-01.coming-soon.9100001'), findsOneWidget);
  });

  testWidgets('with few ratings the shelf is Popular with the hint', (
    tester,
  ) async {
    await openAt(
      tester,
      Paths.home,
      (r) => _home(
        r,
        recs: forYou(
          source: 'popular',
          ratings: 3,
          needed: 7,
          reason: 'too_few_ratings',
        ),
      ),
    );
    await tester.scrollUntilVisible(
      byId('M-HOME-01.for-you.hint'),
      300,
      scrollable: vertical,
    );
    expect(findText('Popular on Solaris'), findsOneWidget);
    expect(
      find.text('Rate 7 more films and this becomes For you.'),
      findsOneWidget,
    );
  });

  testWidgets('a new account gets the first steps', (tester) async {
    await openAt(
      tester,
      Paths.home,
      (r) => {
        ..._home(
          r,
          rooms: false,
          recs: forYou(
            source: 'popular',
            ratings: 0,
            needed: 10,
            reason: 'too_few_ratings',
          ),
        ),
        'GET /api/matches/requests': {
          'received': <Object>[],
          'sent': <Object>[],
        },
      },
    );
    expect(byId('M-HOME-01.welcome'), findsOneWidget);
    expect(find.textContaining('WELCOME TO SOLARIS'), findsOneWidget);
    expect(byId('M-HOME-01.nights'), findsNothing);
  });

  testWidgets(
    'the match request card and film twins show photos, else initials (#431)',
    (tester) async {
      Map<String, Object?> person(String name, String? version) => {
        'id': 'u-$name',
        'username': name,
        'verified': false,
        'photo_version': version,
      };
      Map<String, Object?> twin(String name, String? version) => {
        'user': person(name, version),
        'match_percent': 87,
        'relation': 'none',
        'shared_favorites': <Object>[],
        'shared_favorites_count': 0,
      };
      Map<String, Object?> answers(RequestOptions r) => {
        ..._home(r),
        'GET /api/matches/requests': {
          'received': [
            {'sent_at': '2026-11-13T10:00:00Z', 'user': person('deniz', 'v4')},
          ],
          'sent': <Object>[],
        },
        'GET /api/matches/twins': {
          'status': 'ready',
          'ratings_needed': 0,
          'twins': [twin('mert', 'v5'), twin('selin', null)],
        },
        'GET /api/profiles/deniz/photo': photoAnswer(),
        'GET /api/profiles/mert/photo': photoAnswer(),
      };
      Finder photosIn(String id) =>
          find.descendant(of: byId(id), matching: find.byType(Image));

      final app = await openAt(tester, Paths.home, answers);
      expect(photosIn('M-HOME-01.match-requests'), findsOneWidget);
      expect(
        app.to('/api/profiles/deniz/photo').first.queryParameters['v'],
        'v4',
      );
      await tester.scrollUntilVisible(
        find.text('SE'),
        200,
        scrollable: vertical,
      );
      await tester.pumpAndSettle();
      expect(photosIn('M-HOME-01.twins'), findsOneWidget);
      expect(app.to('/api/profiles/selin/photo'), isEmpty);
    },
  );

  testWidgets('without a photo the match request card shows the initials', (
    tester,
  ) async {
    await openAt(tester, Paths.home, (r) => _home(r));
    final card = byId('M-HOME-01.match-requests');
    expect(
      find.descendant(of: card, matching: find.byType(Image)),
      findsNothing,
    );
    expect(
      find.descendant(of: card, matching: find.text('DE')),
      findsOneWidget,
    );
  });

  testWidgets('Film twins opens from the app bar', (tester) async {
    await openAt(tester, Paths.home, (r) => _home(r));
    await tester.tap(byId('M-HOME-01.film-twins'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.twins), findsOneWidget);
  });

  testWidgets('Home reads everything again when shown again (UI-041)', (
    tester,
  ) async {
    final app = await openAt(tester, Paths.home, (r) => _home(r));
    expect(app.to('/api/matches/requests'), hasLength(1));
    await tester.tap(byId('M-HOME-01.film-twins'));
    await tester.pumpAndSettle();
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.home), findsOneWidget);
    expect(app.to('/api/matches/requests').length, greaterThan(2));
    expect(app.to('/api/film-events/tickets'), hasLength(2));
  });

  testWidgets('pull to refresh reads every section again (UI-041)', (
    tester,
  ) async {
    final app = await openAt(tester, Paths.home, (r) => _home(r));
    await tester.fling(
      find.byType(Scrollable).first,
      const Offset(0, 400),
      1000,
    );
    await tester.pumpAndSettle();
    expect(app.to('/api/matches/requests'), hasLength(2));
    expect(app.to('/api/film-events/tickets'), hasLength(2));
    expect(app.to('/api/matches/twins'), hasLength(2));
  });

  testWidgets('an open vote I have not joined is on Home with Join (RR-087)', (
    tester,
  ) async {
    final deadline = DateTime.now()
        .add(const Duration(days: 1))
        .toUtc()
        .toIso8601String();
    await openAt(tester, Paths.home, (r) {
      final answers = _home(r);
      final page =
          answers['GET /api/rooms/r-1/movie-nights']! as Map<String, Object?>;
      final night = {
        ...((page['items']! as List).first as Map<String, Object?>),
        'voting_deadline': deadline,
        'starts_at': deadline,
        'me': {
          'participant': false,
          'can_manage': false,
          'can_pick': false,
          'can_report': true,
        },
      };
      return {
        ...answers,
        'GET /api/rooms/r-1/movie-nights': {
          ...page,
          'items': [night],
        },
      };
    });
    await tester.scrollUntilVisible(
      byId('M-HOME-01.night.n-1.join'),
      200,
      scrollable: find.byType(Scrollable).first,
    );
    expect(byId('M-HOME-01.night.n-1.join'), findsOneWidget);
  });

  testWidgets('a failed For you offers Try again', (tester) async {
    var fail = true;
    await openAt(tester, Paths.home, (r) {
      final answers = _home(r);
      if (fail) {
        answers['GET /api/recommendations/for-you'] = apiError(500, 'internal');
      }
      return answers;
    });
    await tester.scrollUntilVisible(
      byId('M-HOME-01.for-you.error'),
      300,
      scrollable: vertical,
    );
    fail = false;
    await tester.tap(find.text('Try again'));
    await tester.pumpAndSettle();
    expect(byId('M-HOME-01.for-you'), findsOneWidget);
  });

  group('BG-SCR-01 my Movie Nights across my rooms', () {
    Map<String, Object?> night(
      Map<String, Object?> base,
      String id,
      String state, {
      String? endsAt,
    }) => {...base, 'id': id, 'state': state, 'ends_at': endsAt};

    testWidgets('Home reads GET /api/movie-nights/mine once, in the server\'s '
        'order, named by their rooms (UI-010)', (tester) async {
      final ends = DateTime.now()
          .add(const Duration(minutes: 70, seconds: 30))
          .toUtc()
          .toIso8601String();
      final app = await openAt(tester, Paths.home, (r) {
        final answers = _home(r);
        final base =
            ((answers['GET /api/rooms/r-1/movie-nights']!
                            as Map<String, Object?>)['items']!
                        as List)
                    .first
                as Map<String, Object?>;
        return {
          ...answers,
          'GET /api/movie-nights/mine': {
            'items': [
              night(base, 'n-live', 'live', endsAt: ends),
              night(base, 'n-vote', 'voting'),
            ],
            'has_more': false,
            'page': 1,
          },
        };
      });

      expect(app.to('/api/movie-nights/mine'), hasLength(1));
      expect(app.to('/api/rooms/r-1/movie-nights'), isEmpty);
      expect(byId('M-HOME-01.night.n-live'), findsOneWidget);
      expect(byId('M-HOME-01.night.n-vote'), findsOneWidget);
      // BG-CAT-11: a live night always has ends_at ("1 h 10 min left").
      expect(find.text('Slow Cinema Club · 1 h 10 min left'), findsOneWidget);
      final live = tester.getTopLeft(byId('M-HOME-01.night.n-live')).dy;
      final vote = tester.getTopLeft(byId('M-HOME-01.night.n-vote')).dy;
      expect(live, lessThan(vote));
    });

    testWidgets('an empty answer (the contract placeholder) falls back to my '
        'rooms\' nights', (tester) async {
      final app = await openAt(
        tester,
        Paths.home,
        (r) => {
          ..._home(r),
          'GET /api/movie-nights/mine': {
            'items': <Object>[],
            'has_more': false,
            'page': 1,
          },
        },
      );

      expect(app.to('/api/rooms/r-1/movie-nights'), hasLength(1));
      expect(find.text('Sunday double feature?'), findsOneWidget);
    });
  });
}
