import 'package:go_router/go_router.dart';

import '../../app/paths.dart';
import '../../app/placeholder_screen.dart';
import '../../app/screen_ids.dart';

/// The Rooms tab root (M-CHAT-01), the shell's third branch.
final GoRoute roomsTab = GoRoute(
  path: Paths.rooms,
  builder: (context, state) =>
      const PlaceholderScreen(id: ScreenIds.rooms, tabRoot: true),
);

/// The chat area's pushed screens (M-CHAT-02..10). The fixed paths come before the room id. A
/// room (M-CHAT-10) and a private conversation (M-CHAT-09) share `/rooms/:id`: the screen picks
/// the look from the room's kind.
final List<RouteBase> chatRoutes = [
  GoRoute(
    path: Paths.discoverRooms,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.discoverRooms),
  ),
  GoRoute(
    path: Paths.createRoom,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.createRoom),
  ),
  GoRoute(
    path: Paths.joinWithCode,
    builder: (context, state) =>
        const PlaceholderScreen(id: ScreenIds.joinWithCode),
  ),
  GoRoute(
    path: Paths.roomPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.room,
      details: {'id': state.pathParameters['id']},
    ),
  ),
  _room(Paths.roomPreviewPattern, ScreenIds.roomPreview),
  _room(Paths.roomInfoPattern, ScreenIds.roomInfo),
  _room(Paths.roomMembersPattern, ScreenIds.members),
  _room(Paths.removedUsersPattern, ScreenIds.removedUsers, 'Removed users'),
  _room(Paths.roomInvitesPattern, ScreenIds.invites),
];

GoRoute _room(String path, String id, [String? title]) => GoRoute(
  path: path,
  builder: (context, state) => PlaceholderScreen(
    id: id,
    title: title,
    details: {'room': state.pathParameters['id']},
  ),
);
