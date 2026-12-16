import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/screenings/screenings_parts.dart';
import 'package:solaris/features/screenings/screenings_routes.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';
import '../../core/live/fake_socket.dart';

export 'package:dio/dio.dart' show ResponseBody;

Finder byId(String id) => find.byKey(ValueKey(id));

/// A fake API by "METHOD /path"; each entry is a list of answers used in turn (the last one
/// repeats). Unknown routes answer `404`.
class FakeApi {
  FakeApi(this.routes);

  final Map<String, List<ResponseBody Function()>> routes;
  final calls = <String>[];
  final bodies = <String, Object?>{};
  final _used = <String, int>{};

  ResponseBody answer(RequestOptions request) {
    final key = '${request.method} ${request.uri.path}';
    calls.add(key);
    final data = request.data;
    bodies[key] = data is String && data.isNotEmpty ? jsonDecode(data) : data;
    final answers = routes[key];
    if (answers == null) return apiError(404, 'not_found', 'Not found.');
    final index = _used[key] ?? 0;
    _used[key] = index + 1;
    return answers[index < answers.length ? index : answers.length - 1]();
  }
}

ResponseBody Function() ok(Object body, [int status = 200]) =>
    () => json(status, body);
ResponseBody Function() noContent() =>
    () => ResponseBody.fromString('', 204);
ResponseBody Function() refused(int status, String code, String message) =>
    () => apiError(status, code, message);

/// Shows the screenings screen at [location] over [api], at the fixed time [now]. `/` shows
/// [home] (a widget that other screens embed, such as the ticket cards).
Future<void> pumpAt(
  WidgetTester tester,
  String location,
  FakeApi api, {
  required DateTime now,
  Widget home = const SizedBox(),
  LiveConnection? live,
}) async {
  screeningsClock = () => now;
  addTearDown(() => screeningsClock = DateTime.now);
  final dio = Dio(BaseOptions(baseUrl: 'http://solaris.test'))
    ..httpClientAdapter = FakeAdapter(api.answer);
  final router = GoRouter(
    initialLocation: location,
    routes: [
      GoRoute(
        path: '/',
        builder: (context, state) => Scaffold(body: ListView(children: [home])),
      ),
      ...screeningsRoutes(),
    ],
  );
  await tester.pumpWidget(
    AppScope(
      session: SessionController(MemoryTokenStore()),
      api: SolarisApi(dio),
      live: live,
      child: MaterialApp.router(
        theme: SolarisTheme.dark(),
        routerConfig: router,
      ),
    ),
  );
  await tester.pumpAndSettle();
}

/// A signed-in live connection whose socket the test drives; give [connection] to [pumpAt].
class FakeLive {
  FakeLive._(this.connection, this._sockets);

  final LiveConnection connection;
  final List<FakeSocket> _sockets;

  static Future<FakeLive> start() async {
    final session = SessionController(MemoryTokenStore());
    await session.signIn(const Tokens(accessToken: 'a', refreshToken: 'r'));
    final sockets = <FakeSocket>[];
    final live = LiveConnection(
      session: session,
      baseUrl: 'http://solaris.test',
      ticket: () async => 't',
      connect: (_) async {
        final socket = FakeSocket();
        sockets.add(socket);
        return socket;
      },
    );
    addTearDown(live.dispose);
    return FakeLive._(live, sockets);
  }

  /// Closes the screen, then lets the connection's last timers run (it lingers 1 s).
  Future<void> close(WidgetTester tester) async {
    await tester.pumpWidget(const SizedBox());
    await tester.pump(const Duration(seconds: 2));
  }

  /// The room says that [type] changed for [id] (`screenings.night_updated`, design J3).
  void say(String type, String id) => _sockets.single.say(
    jsonEncode({
      'type': type,
      'data': {'id': id},
    }),
  );
}

/// Lets the API calls started by an action reach the fake API (Dio encodes a request body with
/// real asynchrony, which the test clock does not run). Animations finish first, since a swiped
/// card votes when it has left.
Future<void> settle(WidgetTester tester) async {
  await tester.pumpAndSettle();
  await tester.runAsync(
    () => Future<void>.delayed(const Duration(milliseconds: 20)),
  );
  await tester.pumpAndSettle();
}

/// Scrolls the screen's list until the element [id] is built and visible, then taps it.
Future<void> tapIn(WidgetTester tester, String id) async {
  await tester.scrollUntilVisible(
    byId(id),
    200,
    scrollable: find.byType(Scrollable).first,
  );
  await tester.ensureVisible(byId(id));
  await tester.pumpAndSettle();
  await tester.tap(byId(id));
}

const ada = {'id': 'u-ada', 'username': 'ada', 'verified': false};
const deniz = {'id': 'u-deniz', 'username': 'deniz', 'verified': true};

const winterSleep = {
  'directors': <Object?>[],
  'turkish_date': false,
  'platforms': <Object?>[],
  'id': 265177,
  'title': 'Winter Sleep',
  'original_title': 'Kış Uykusu',
  'release_year': 2014,
  'runtime_minutes': 196,
  'poster_path': null,
};

const fallenLeaves = {
  'directors': <Object?>[],
  'turkish_date': false,
  'platforms': <Object?>[],
  'id': 986280,
  'title': 'Fallen Leaves',
  'original_title': 'Kuolleet lehdet',
  'release_year': 2023,
  'runtime_minutes': 81,
  'poster_path': null,
};

/// Now in the tests of nights: two hours before the voting deadline.
final nightNow = DateTime.utc(2026, 12, 3, 18);

Map<String, Object?> votingNight({
  bool participant = true,
  bool canManage = true,
  bool canPick = false,
  bool canReport = false,
  String? title = 'Friday sci-fi',
  String state = 'voting',
  int participants = 3,
  Object? winner,
  String? cancelled,
}) => {
  'finished_voter_ids': <Object?>[],
  'id': 'n-friday',
  'room': 'r-club',
  'title': title,
  'created_by': ada,
  'created_by_name': 'ada',
  'starts_at': '2026-12-04T18:00:00Z',
  'voting_deadline': '2026-12-03T20:00:00Z',
  'state': state,
  'winner': winner,
  'ends_at': null,
  'time_changed': false,
  'cancelled': cancelled,
  'participant_count': participants,
  'participants': participants == 1 ? [ada] : [ada, deniz],
  'finished_voters': 1,
  'me': {
    'participant': participant,
    'can_manage': canManage,
    'can_pick': canPick,
    'can_report': canReport,
  },
  'candidates': [
    {
      'film': winterSleep,
      'source': 'added',
      'added_by': deniz,
      'added_by_name': 'deniz',
      'my_vote': true,
    },
    {
      'film': fallenLeaves,
      'source': 'suggested',
      'added_by': null,
      'added_by_name': null,
      'my_vote': null,
    },
  ],
};

const fallenLeavesPage = {
  'film': {
    'turkish_date': false,
    'platforms': <Object?>[],
    'upcoming': false,
    'id': 986280,
    'title': 'Fallen Leaves',
    'original_title': 'Kuolleet lehdet',
    'release_year': 2023,
    'runtime_minutes': 81,
    'poster_path': null,
    'genres': ['Drama'],
    'directors': <Object>[],
  },
  'details': {
    'overview': 'Two lonely people meet in Helsinki.',
    'backdrop_path': null,
    'cast': <Object>[],
    'platforms': [
      {
        'kinds': ['stream'],
        'key': 'netflix',
        'name': 'Netflix',
        'search_url': 'https://www.netflix.com/search?q=Fallen',
      },
    ],
  },
};

/// Now in the tests of events: eleven days before the screening.
final eventNow = DateTime.utc(2026, 12, 1, 12);

Map<String, Object?> festivalEvent({
  bool going = true,
  bool hasTicket = true,
  bool canManage = true,
  bool canReport = false,
  String? cancelled,
}) => {
  'id': 'e-atlas',
  'room': 'r-club',
  'film': winterSleep,
  'created_by': ada,
  'created_by_name': 'ada',
  'starts_at': '2026-12-12T17:30:00Z',
  'venue_name': 'Atlas 1948',
  'venue_address': 'İstiklal Cd. 131, Beyoğlu',
  'festival_url': 'https://film.iksv.org/en',
  'ticket_url': 'https://biletinial.com/atlas',
  'note': 'Meet at the entrance.',
  'changed': false,
  'cancelled': cancelled,
  'going_count': 3,
  'going': [ada, deniz],
  'me': {
    'going': going,
    'has_ticket': hasTicket,
    'can_manage': canManage,
    'can_report': canReport,
  },
};
