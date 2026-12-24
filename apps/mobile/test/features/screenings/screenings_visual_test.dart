@Tags(['visual'])
library;

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/core/session/google_auth.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/screenings/cards.dart';
import 'package:solaris/features/screenings/create_event_screen.dart';
import 'package:solaris/features/screenings/create_night_screen.dart';
import 'package:solaris/features/screenings/event_screen.dart';
import 'package:solaris/features/screenings/new_plan_sheet.dart';
import 'package:solaris/features/screenings/night_screen.dart';

import '../../core/api/fake_http.dart';
import '../../support/accounts.dart';
import '../../visual/visual_harness.dart';
import 'fixtures.dart';

/// The screenings screens at the design's phone sizes, the API answering from the fixtures
/// (no network: posters show their placeholders). Shots go to
/// `$VISUAL_OUT/screenings-<shot>-<width>.png`.
Widget Function(Widget app) _scope(Map<String, Object?> answers) => (app) {
  final session = SessionController(MemoryTokenStore())
    ..updateMe(Me.fromJson(meJson()));
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = FakeAdapter((request) {
      final key = '${request.method} ${request.path}';
      final answer = answers[key];
      if (answer is ResponseBody) return answer;
      if (answer != null) return json(200, answer);
      if (key == 'GET /api/rooms/$roomId') return json(200, room());
      return apiError(404, 'not_found');
    });
  return AppScope(
    session: session,
    api: SolarisApi(dio),
    google: const NoGoogle(),
    child: app,
  );
};

final _nightPath = '/api/movie-nights/$nightId';
final _eventPath = '/api/film-events/$eventId';

final _people = [
  deniz,
  ece,
  selin,
  person('mert'),
  person('ayse'),
  person('can'),
];

final _five = [
  candidate(fallenLeaves, myVote: true),
  candidate(perfectDays, myVote: false),
  candidate(winterSleep, source: 'added', addedBy: selin, myVote: true),
  candidate(
    film(843527, 'Decision to Leave', year: 2022, runtime: 138),
    source: 'added',
    addedBy: deniz,
  ),
  candidate(film(666277, 'Past Lives', runtime: 106)),
];

final _scheduled = night(
  state: 'scheduled',
  winner: fallenLeaves,
  deadline: inHours(-2),
  startsAt: inHours(21.25),
  participants: _people,
);

class _Shot {
  const _Shot(this.screen, this.answers, {this.then});

  final Widget Function() screen;
  final Map<String, Object?> answers;
  final Future<void> Function(WidgetTester tester)? then;
}

Future<void> _tap(WidgetTester tester, String id) async {
  await tester.ensureVisible(find.byKey(ValueKey(id)));
  await tester.pump();
  await tester.tap(find.byKey(ValueKey(id)));
  await tester.pump();
  await tester.pump(const Duration(milliseconds: 600));
}

void main() {
  final shots = <String, _Shot>{
    'create-night': _Shot(() => const CreateNightScreen(roomId: roomId), {}),
    'create-night-for-two': _Shot(
      () => const CreateNightScreen(roomId: roomId),
      {
        'GET /api/rooms/$roomId': room(kind: 'direct'),
        'GET /api/rooms/$roomId/members': [
          {'user': ece, 'role': 'member', 'joined_at': '2026-09-02T10:00:00Z'},
          {
            'user': selin,
            'role': 'member',
            'joined_at': '2026-09-02T10:00:00Z',
          },
        ],
      },
    ),
    'create-event-errors': _Shot(
      () => const CreateEventScreen(roomId: roomId),
      {},
      then: (tester) async {
        await tester.enterText(
          find.byKey(const ValueKey('M-EVENT-01.ticket-url')),
          'http://kadikoysinemasi.example/tickets',
        );
        await _tap(tester, 'M-EVENT-01.create');
      },
    ),
    'night-voting': _Shot(() => const NightScreen(nightId: nightId), {
      'GET $_nightPath': night(
        participants: _people,
        candidates: _five,
        finishedVoters: 4,
      ),
    }),
    'night-join': _Shot(() => const NightScreen(nightId: nightId), {
      'GET $_nightPath': night(
        participants: _people,
        candidates: _five,
        mine: me(participant: false),
      ),
    }),
    'night-creator-full': _Shot(() => const NightScreen(nightId: nightId), {
      'GET $_nightPath': night(
        title: 'Averyveryverylongnightnamewithoutanyspacesatall',
        participants: [ece],
        candidates: [
          for (var i = 0; i < 10; i++)
            candidate(film(100 + i, 'Supercalifragilisticexpialidocious $i')),
        ],
        mine: me(canManage: true, canReport: false),
      ),
    }),
    'night-cancelled': _Shot(() => const NightScreen(nightId: nightId), {
      'GET $_nightPath': night(
        state: 'cancelled',
        cancelled: 'creator',
        participants: _people,
        candidates: _five,
      ),
    }),
    'night-add-film': _Shot(
      () => const NightScreen(nightId: nightId),
      {
        'GET $_nightPath': night(participants: _people, candidates: _five),
        'GET /api/films': {
          'films': [
            {
              'id': fallenLeaves['id'],
              'title': 'Fallen Leaves',
              'original_title': 'Kuolleet lehdet',
              'genres': ['Drama'],
              'poster_path': null,
              'release_year': 2023,
              'directors': <Object?>[],
            },
            {
              'id': 2,
              'title': 'Fallen Angels',
              'original_title': 'Do lok tin si',
              'genres': ['Drama'],
              'poster_path': null,
              'release_year': 1995,
              'directors': <Object?>[],
            },
          ],
          'page': 1,
          'has_more': false,
          'total': 1,
        },
      },
      then: (tester) async {
        await _tap(tester, 'M-NIGHT-03.add-film');
        await tester.enterText(
          find.byKey(const ValueKey('M-NIGHT-03.add-sheet.query')),
          'fallen',
        );
        await _tap(tester, 'M-NIGHT-03.add-sheet.search');
      },
    ),
    'vote': _Shot(
      () => const NightScreen(nightId: nightId, view: NightView.vote),
      {
        'GET $_nightPath': night(
          participants: _people,
          candidates: [
            candidate(fallenLeaves, myVote: true),
            candidate(perfectDays, myVote: false),
            candidate(winterSleep, source: 'added', addedBy: selin),
            ..._five.skip(3),
          ],
          finishedVoters: 5,
        ),
      },
    ),
    'vote-done': _Shot(
      () => const NightScreen(nightId: nightId, view: NightView.vote),
      {
        'GET $_nightPath': night(
          participants: _people,
          candidates: [
            for (final c in _five) {...c, 'my_vote': c['my_vote'] ?? true},
          ],
          finishedVoters: 6,
        ),
      },
    ),
    'result': _Shot(() => const NightScreen(nightId: nightId), {
      'GET $_nightPath': _scheduled,
      'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
    }, then: (tester) => tester.pump(const Duration(milliseconds: 700))),
    // The creator still changes the times or cancels (MCB-001).
    'result-managed': _Shot(
      () => const NightScreen(nightId: nightId),
      {
        'GET $_nightPath': {..._scheduled, 'me': me(canManage: true)},
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      },
      then: (tester) async {
        await tester.ensureVisible(
          find.byKey(const ValueKey('M-NIGHT-05.cancel')),
        );
        await tester.pump();
      },
    ),
    'pick': _Shot(() => const NightScreen(nightId: nightId), {
      'GET $_nightPath': night(
        state: 'awaiting_pick',
        deadline: inHours(-1),
        candidates: _five,
        mine: me(canPick: true, canManage: true, canReport: false),
      ),
    }, then: (tester) => _tap(tester, 'M-NIGHT-05.pick-${perfectDays['id']}')),
    'waiting-for-pick': _Shot(() => const NightScreen(nightId: nightId), {
      'GET $_nightPath': night(
        state: 'awaiting_pick',
        deadline: inHours(-1),
        candidates: _five,
      ),
    }),
    'countdown': _Shot(
      () => const NightScreen(nightId: nightId, view: NightView.countdown),
      {
        'GET $_nightPath': _scheduled,
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      },
    ),
    'live': _Shot(() => const NightScreen(nightId: nightId), {
      'GET $_nightPath': night(
        state: 'live',
        winner: fallenLeaves,
        startsAt: inHours(-0.2),
        endsAt: inHours(1.2),
        participants: _people,
      ),
      'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
    }),
    // A live night for someone who did not join (RR-082).
    'live-not-joined': _Shot(() => const NightScreen(nightId: nightId), {
      'GET $_nightPath': night(
        state: 'live',
        winner: fallenLeaves,
        deadline: inHours(-2),
        startsAt: inHours(-0.2),
        endsAt: inHours(1.2),
        participants: _people,
        mine: me(participant: false),
      ),
      'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
    }),
    'event': _Shot(() => const EventScreen(eventId: eventId), {
      'GET $_eventPath': event(),
    }),
    'event-ticket': _Shot(() => const EventScreen(eventId: eventId), {
      'GET $_eventPath': event(
        mine: attendance(going: true, ticket: true, canManage: true),
        going: [ece, deniz, selin, person('mert')],
      ),
    }),
    'event-cancelled': _Shot(() => const EventScreen(eventId: eventId), {
      'GET $_eventPath': event(
        cancelled: 'creator',
        venueName: 'Kadıköysinemasıhallonewithaverylongnamewithoutspaces',
      ),
    }),
    'not-found': _Shot(() => const EventScreen(eventId: eventId), {}),
    'new-plan': _Shot(
      () => Builder(
        builder: (context) => Scaffold(
          body: Center(
            child: TextButton(
              key: const ValueKey('open'),
              onPressed: () =>
                  showNewPlanSheet(context, roomId: roomId, direct: false),
              child: const Text('Open'),
            ),
          ),
        ),
      ),
      {},
      then: (tester) async {
        await tester.tap(find.byKey(const ValueKey('open')));
        await tester.pump();
        await tester.pump(const Duration(milliseconds: 600));
      },
    ),
    'cards': _Shot(
      () => Scaffold(
        body: SingleChildScrollView(
          padding: const EdgeInsets.all(16),
          child: Column(
            children: [
              MovieNightCard(
                night: MovieNight.fromJson(
                  night(participants: _people, candidates: _five),
                ),
              ),
              const SizedBox(height: 16),
              MovieNightCard(
                night: MovieNight.fromJson(
                  night(
                    id: 'n-2',
                    state: 'cancelled',
                    cancelled: 'creator',
                    candidates: _five,
                  ),
                ),
              ),
              const SizedBox(height: 16),
              FilmEventCard(event: FilmEvent.fromJson(event())),
              const SizedBox(height: 16),
              FilmEventCard(
                event: FilmEvent.fromJson(
                  event(id: 'e-2', cancelled: 'creator'),
                ),
              ),
            ],
          ),
        ),
      ),
      {},
    ),
    'cards-going-too-late': _Shot(
      () => Scaffold(
        body: SingleChildScrollView(
          padding: const EdgeInsets.all(16),
          child: Column(
            children: [
              // M-EVENT-03.im-going (RR-025).
              FilmEventCard(
                event: FilmEvent.fromJson(
                  event(id: 'e-3', mine: attendance(going: true)),
                ),
              ),
              const SizedBox(height: 16),
              // M-NIGHT-08.too-late-to-join (RR-025).
              MovieNightCard(
                night: MovieNight.fromJson(
                  night(
                    id: 'n-3',
                    state: 'scheduled',
                    deadline: inHours(-2),
                    startsAt: inHours(20),
                    winner: fallenLeaves,
                    mine: me(participant: false),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
      {},
    ),
  };
  for (final MapEntry(key: name, value: shot) in shots.entries) {
    for (final MapEntry(key: width, value: size) in phoneSizes.entries) {
      testWidgets('screenings $name at $width', (tester) async {
        await shoot(
          tester,
          shot.screen(),
          'screenings-$name-$width',
          size: size,
          settle: const Duration(seconds: 1),
          around: _scope(shot.answers),
          then: shot.then == null ? null : () => shot.then!(tester),
        );
        expect(tester.takeException(), isNull);
        // Let the platform and film requests started by the screen finish.
        await tester.pumpWidget(const SizedBox());
        await tester.pump(const Duration(seconds: 2));
      });
    }
  }
}
