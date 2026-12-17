import 'package:go_router/go_router.dart';

import '../../app/paths.dart';
import '../../app/placeholder_screen.dart';
import '../../app/screen_ids.dart';

/// The screenings area's screens: Movie Nights (M-NIGHT-02..07) and Film Events (M-EVENT-01,
/// M-EVENT-02). The New… menu (M-NIGHT-01) is a sheet in the room; the night and event cards
/// (M-NIGHT-08, M-EVENT-03) are `NightCard` / `EventCard` in the room's timeline.
final List<RouteBase> screeningsRoutes = [
  GoRoute(
    path: Paths.nightPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.movieNight,
      details: {'id': state.pathParameters['id']},
    ),
    routes: [
      _night('vote', ScreenIds.swipeVoting),
      _night('result', ScreenIds.nightResult),
      _night('countdown', ScreenIds.nightCountdown),
      _night('live', ScreenIds.liveNight),
    ],
  ),
  GoRoute(
    path: Paths.eventPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.filmEvent,
      details: {'id': state.pathParameters['id']},
    ),
  ),
  GoRoute(
    path: Paths.newNightPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.createNight,
      details: {'room': state.pathParameters['room']},
    ),
  ),
  GoRoute(
    path: Paths.newEventPattern,
    builder: (context, state) => PlaceholderScreen(
      id: ScreenIds.createEvent,
      details: {'room': state.pathParameters['room']},
    ),
  ),
];

GoRoute _night(String path, String id) => GoRoute(
  path: path,
  builder: (context, state) =>
      PlaceholderScreen(id: id, details: {'id': state.pathParameters['id']}),
);
