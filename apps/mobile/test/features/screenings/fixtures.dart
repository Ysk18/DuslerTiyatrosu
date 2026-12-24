/// API answers for the screenings screens, shaped like `MovieNight`, `FilmEvent` and
/// `RoomDetails` in `contracts/openapi.json`. Ece (`meJson()`) is the signed-in user.
library;

import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';

const roomId = '01900000-0000-7000-8000-00000000c001';
const nightId = '01900000-0000-7000-8000-00000000c101';
const eventId = '01900000-0000-7000-8000-00000000c301';

String inHours(num hours) => DateTime.now()
    .toUtc()
    .add(Duration(minutes: (hours * 60).round()))
    .toIso8601String();
String inDays(num days) => inHours(days * 24);

Map<String, Object?> person(String username, {bool verified = false}) => {
  'id': 'u-$username',
  'username': username,
  'verified': verified,
};

final ece = person('ece');
final deniz = person('deniz', verified: true);
final selin = person('selin');

Map<String, Object?> film(
  int id,
  String title, {
  int? year = 2023,
  int? runtime = 81,
  List<Map<String, Object?>> directors = const [],
  List<Map<String, Object?>> platforms = const [],
}) => {
  'id': id,
  'title': title,
  'original_title': title,
  'poster_path': null,
  'release_year': year,
  'runtime_minutes': runtime,
  'directors': directors,
  'platforms': platforms,
};

final fallenLeaves = film(986280, 'Fallen Leaves');
final perfectDays = film(976893, 'Perfect Days', runtime: 124);
final winterSleep = film(265180, 'Winter Sleep', year: 2014, runtime: 196);

Map<String, Object?> candidate(
  Map<String, Object?> film, {
  String source = 'suggested',
  Map<String, Object?>? addedBy,
  bool? myVote,
}) => {
  'film': film,
  'source': source,
  'added_by': addedBy,
  'added_by_name': addedBy?['username'],
  'my_vote': myVote,
};

Map<String, Object?> me({
  bool participant = true,
  bool canManage = false,
  bool canPick = false,
  bool canReport = true,
}) => {
  'participant': participant,
  'can_manage': canManage,
  'can_pick': canPick,
  'can_report': canReport,
};

Map<String, Object?> night({
  String id = nightId,
  String? title = 'Friday Kaurismäki?',
  String state = 'voting',
  String? startsAt,
  String? deadline,
  String? endsAt,
  String? cancelled,
  bool timeChanged = false,
  List<Map<String, Object?>>? participants,
  List<Map<String, Object?>>? candidates,
  Map<String, Object?>? winner,
  Map<String, Object?>? mine,
  int finishedVoters = 1,
  List<String> finishedVoterIds = const [],
}) {
  final people = participants ?? [deniz, ece, selin];
  return {
    'id': id,
    'room': roomId,
    'title': title,
    'created_by': deniz,
    'created_by_name': 'deniz',
    'starts_at': startsAt ?? inDays(3),
    'voting_deadline': deadline ?? inDays(2),
    'ends_at': endsAt,
    'state': state,
    'cancelled': cancelled,
    'time_changed': timeChanged,
    'participant_count': people.length,
    'participants': people,
    'finished_voters': finishedVoters,
    'finished_voter_ids': finishedVoterIds,
    'candidates':
        candidates ??
        [
          candidate(fallenLeaves),
          candidate(perfectDays, source: 'added', addedBy: deniz),
          candidate(winterSleep, source: 'added', addedBy: selin),
        ],
    'winner': winner,
    'me': mine ?? me(),
  };
}

Map<String, Object?> attendance({
  bool going = false,
  bool ticket = false,
  bool canManage = false,
  bool canEditTexts = false,
  bool canReport = true,
}) => {
  'going': going,
  'has_ticket': ticket,
  'can_manage': canManage,
  'can_edit_texts': canEditTexts,
  'can_report': canReport,
};

Map<String, Object?> event({
  String id = eventId,
  String? startsAt,
  String venueName = 'Kadıköy Sineması',
  String? cancelled,
  bool changed = false,
  Map<String, Object?>? mine,
  List<Map<String, Object?>>? going,
}) {
  final people = going ?? [deniz, selin];
  return {
    'id': id,
    'room': roomId,
    'film': film(1001, 'About Dry Grasses'),
    'created_by': deniz,
    'created_by_name': 'deniz',
    'starts_at': startsAt ?? inDays(5),
    'venue_name': venueName,
    'venue_address': 'Bahariye Cd. 23, Kadıköy',
    'ticket_url': 'https://tickets.example/dry-grasses',
    'festival_url': 'https://festival.example/dry-grasses',
    'note': 'Q&A with the translator after the film.',
    'changed': changed,
    'cancelled': cancelled,
    'going_count': people.length,
    'going': people,
    'me': mine ?? attendance(),
  };
}

Map<String, Object?> room({String kind = 'private', String? name}) => {
  'id': roomId,
  'kind': kind,
  'name': kind == 'direct' ? null : (name ?? 'Slow Cinema Club'),
  'description': null,
  'members': 24,
  'role': 'member',
  'muted': false,
};

Map<String, Object?> filmPage(Map<String, Object?> film) => {
  'film': {
    ...film,
    'genres': ['Drama'],
    'directors': [
      {'id': 1, 'name': 'Aki Kaurismäki'},
    ],
    'turkish_date': false,
    'upcoming': false,
  },
  'details': {
    'backdrop_path': null,
    'overview': 'Two lonely people meet in Helsinki.',
    'directors': <Object?>[],
    'cast': <Object?>[],
    'platforms': [
      {
        'key': 'mubi',
        'name': 'MUBI',
        'search_url': 'https://mubi.com/search?q=Fallen%20Leaves',
        'kinds': <Object?>[],
      },
    ],
  },
};

typedef Answer = FutureOr<ResponseBody> Function(RequestOptions request);

/// An answer per `METHOD /path`: a JSON body, a [ResponseBody], a list (one per call, the last
/// one repeats) or an [Answer]. `GET /api/auth/me` is Ece; anything else is a `404`.
Handler screeningsApi(Map<String, Object?> routes) {
  final calls = <String, int>{};
  return (request) {
    final key = '${request.method} ${request.path}';
    if (!routes.containsKey(key)) {
      if (key == 'GET /api/auth/me') return json(200, meJson());
      if (key == 'GET /api/rooms/$roomId') return json(200, room());
      return apiError(404, 'not_found');
    }
    var answer = routes[key];
    if (answer is Seq) {
      final n = calls[key] = (calls[key] ?? 0) + 1;
      answer = answer.items[(n - 1).clamp(0, answer.items.length - 1)];
    }
    if (answer is ResponseBody) return answer;
    if (answer is Answer) return answer(request);
    return json(200, answer ?? const <String, Object?>{});
  };
}

/// Answers in turn: the first call gets the first one, the last one repeats.
class Seq {
  const Seq(this.items);
  final List<Object?> items;
}

/// The app, signed in as Ece, on [path].
Future<TestApp> openAt(
  WidgetTester tester,
  String path,
  Map<String, Object?> routes,
) async {
  final app = await TestApp.pump(
    tester,
    handler: screeningsApi(routes),
    stored: storedTokens,
  );
  await app.go(tester, path);
  return app;
}

/// The requests with [method] to [path].
List<RequestOptions> sentTo(TestApp app, String method, String path) =>
    app.to(path).where((request) => request.method == method).toList();
