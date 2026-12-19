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
import 'package:solaris/design/design.dart';
import 'package:solaris/features/chat/create_room_screen.dart';
import 'package:solaris/features/chat/discover_screen.dart';
import 'package:solaris/features/chat/invites_screen.dart';
import 'package:solaris/features/chat/join_code_screen.dart';
import 'package:solaris/features/chat/members_screen.dart';
import 'package:solaris/features/chat/room_info_screen.dart';
import 'package:solaris/features/chat/room_screen.dart';
import 'package:solaris/features/chat/rooms_screen.dart';

import '../../core/api/fake_http.dart';
import '../../support/accounts.dart';
import '../../visual/visual_harness.dart';
import 'fixtures.dart';

/// The chat screens at the design's phone sizes, the API answering from the fixtures. Shots go
/// to `$VISUAL_OUT/chat-<screen>-<width>.png`.
Widget _scoped(Widget screen, Map<String, Object?> answers) {
  final session = SessionController(MemoryTokenStore())
    ..updateMe(Me.fromJson(meJson()));
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = FakeAdapter((request) {
      final answer = answers['${request.method} ${request.path}'];
      if (answer is ResponseBody) return answer;
      if (answer != null) return json(200, answer);
      return apiError(404, 'not_found');
    });
  return AppScope(
    session: session,
    api: SolarisApi(dio),
    google: const NoGoogle(),
    child: screen,
  );
}

final _zeynep = chatUser('u-zeynep', 'zeynep_arslan', verified: true);

final _timeline = [
  message(
    'm-1',
    _zeynep,
    'Long thread: I keep thinking about how Kaurismäki stages the radio. Every time the '
        'lovers almost connect, the news cuts in.',
    minute: 2,
  ),
  message('m-2', selin, 'Review here: https://solaris.app/r/8f2k', minute: 5),
  message('m-3', ece, 'Yes! The dog scene. And the trial.', minute: 7),
  message(
    'm-4',
    selin,
    'The last shot is his face.',
    minute: 9,
    spoilerFilm: 27205,
  ),
  message(
    'm-5',
    deniz,
    '',
    minute: 10,
    kind: 'card',
    card: {'type': 'movie_night', 'id': 'n-1'},
  ),
  message('m-6', ece, '', minute: 12, kind: 'deleted'),
  message(
    'm-7',
    deniz,
    'Averyveryverylongwordwithoutanyspacesatalltotestwrapping',
    minute: 14,
  ),
];

final _base = <String, Object?>{
  ...roomAnswers(messages: _timeline),
  'GET /api/films/27205': filmPage(27205, 'Anatomy of a Fall'),
  'GET /api/rooms/r-club/invites': [
    invite('K7QM2X9P'),
    invite('Z2RA6KMZ', days: 3),
  ],
  'GET /api/rooms/r-club/removals': [removal(chatUser('u-x', 'reel_talk_99'))],
  'GET /api/verification/me': {'application': null},
  'GET /api/rooms/public': [
    publicRoom('r-full', 'Kadıköy Film Society', members: 100),
    publicRoom('r-moda', 'Moda Thursday Screenings', members: 87),
    publicRoom('r-itu', 'İTÜ Sinema Kulübü', members: 73, description: null),
  ],
  'GET /api/matches': {
    'matches': [
      {'user': selin, 'matched_at': '2026-11-03T10:00:00Z'},
    ],
  },
};

final _conversation = <String, Object?>{
  ...roomAnswers(
    room: withDeniz,
    messages: [
      message(
        'c-1',
        deniz,
        'Did you finish Anatomy of a Fall?',
        room: 'r-deniz',
        minute: 10,
      ),
      message(
        'c-2',
        ece,
        'Yes! The dog scene. And the trial.',
        room: 'r-deniz',
        minute: 12,
      ),
      message(
        'c-3',
        deniz,
        'Movie night on Friday?',
        room: 'r-deniz',
        minute: 40,
      ),
    ],
    roomMembers: [
      {'user': ece, 'role': 'member', 'joined_at': '2026-09-02T10:00:00Z'},
      {'user': deniz, 'role': 'member', 'joined_at': '2026-09-02T10:00:00Z'},
    ],
  ),
  'GET /api/matches/twins/u-deniz': {
    'user': deniz,
    'match_percent': 81,
    'relation': 'matched',
    'shared_favorites': <Object?>[],
    'loved_unseen': <Object?>[],
    'films_hidden': false,
  },
};

void main() {
  final lounge = publicRoom('r-moda', 'Moda Thursday Screenings', members: 87);
  final screens = <String, (Widget Function(), Map<String, Object?>)>{
    'rooms': (() => const RoomsScreen(), _base),
    'rooms-messages': (() => const RoomsScreen(messages: true), _base),
    'rooms-empty': (() => const RoomsScreen(), roomAnswers(rooms: [])),
    'discover': (() => const DiscoverRoomsScreen(), _base),
    'preview': (
      () => Scaffold(
        body: Align(
          alignment: Alignment.bottomCenter,
          child: SolarisBottomSheet(
            id: 'M-CHAT-03',
            content: RoomPreview(room: _toView(lounge), onJoined: () {}),
          ),
        ),
      ),
      _base,
    ),
    'create': (() => const CreateRoomScreen(), _base),
    'join': (() => const JoinCodeScreen(), _base),
    'room': (() => const RoomScreen(roomId: 'r-club'), _base),
    'room-empty': (() => const RoomScreen(roomId: 'r-club'), roomAnswers()),
    'conversation': (() => const RoomScreen(roomId: 'r-deniz'), _conversation),
    'info': (() => const RoomInfoScreen(roomId: 'r-club'), _base),
    'members': (() => const MembersScreen(roomId: 'r-club'), _base),
    'removed': (() => const RemovedUsersScreen(roomId: 'r-club'), _base),
    'invites': (() => const InvitesScreen(roomId: 'r-club'), _base),
  };
  for (final MapEntry(key: name, value: (build, answers)) in screens.entries) {
    for (final MapEntry(key: width, value: size) in phoneSizes.entries) {
      testWidgets('chat $name at $width', (tester) async {
        await shoot(
          tester,
          _scoped(build(), answers),
          'chat-$name-$width',
          size: size,
          settle: const Duration(seconds: 2),
        );
        expect(tester.takeException(), isNull);
      });
    }
  }
}

PublicRoomView _toView(Map<String, Object?> json) =>
    PublicRoomView.fromJson(json);
