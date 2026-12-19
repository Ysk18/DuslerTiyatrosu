import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/paths.dart';
import 'create_room_screen.dart';
import 'discover_screen.dart';
import 'invites_screen.dart';
import 'join_code_screen.dart';
import 'members_screen.dart';
import 'room_info_screen.dart';
import 'room_screen.dart';
import 'rooms_screen.dart';

/// The Rooms tab root (M-CHAT-01), the shell's third branch.
final GoRoute roomsTab = GoRoute(
  path: Paths.rooms,
  builder: (context, state) => const RoomsScreen(),
);

/// The chat area's pushed screens (M-CHAT-02..10). The fixed paths come before the room id. A
/// room (M-CHAT-10) and a private conversation (M-CHAT-09) share `/rooms/:id`: the screen picks
/// the look from the room's kind.
final List<RouteBase> chatRoutes = [
  GoRoute(
    path: Paths.discoverRooms,
    builder: (context, state) => const DiscoverRoomsScreen(),
  ),
  GoRoute(
    path: Paths.createRoom,
    builder: (context, state) => const CreateRoomScreen(),
  ),
  GoRoute(
    path: Paths.joinWithCode,
    builder: (context, state) => const JoinCodeScreen(),
  ),
  GoRoute(
    path: Paths.roomPattern,
    builder: (context, state) {
      final id = state.pathParameters['id']!;
      return RoomScreen(key: ValueKey('room-$id'), roomId: id);
    },
  ),
  GoRoute(
    path: Paths.roomPreviewPattern,
    builder: (context, state) => RoomPreviewScreen(
      roomId: state.pathParameters['id']!,
      room: switch (state.extra) {
        final api.PublicRoomView room => room,
        _ => null,
      },
    ),
  ),
  GoRoute(
    path: Paths.roomInfoPattern,
    builder: (context, state) =>
        RoomInfoScreen(roomId: state.pathParameters['id']!),
  ),
  GoRoute(
    path: Paths.roomMembersPattern,
    builder: (context, state) =>
        MembersScreen(roomId: state.pathParameters['id']!),
  ),
  GoRoute(
    path: Paths.removedUsersPattern,
    builder: (context, state) =>
        RemovedUsersScreen(roomId: state.pathParameters['id']!),
  ),
  GoRoute(
    path: Paths.roomInvitesPattern,
    builder: (context, state) =>
        InvitesScreen(roomId: state.pathParameters['id']!),
  ),
];
