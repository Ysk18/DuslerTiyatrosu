import 'package:go_router/go_router.dart';

import '../../app/paths.dart';
import 'create_event_screen.dart';
import 'create_night_screen.dart';
import 'event_screen.dart';
import 'night_screen.dart';

/// The screenings area's screens: Movie Nights (M-NIGHT-02..07) and Film Events (M-EVENT-01,
/// M-EVENT-02). The New… menu (M-NIGHT-01) is `showNewPlanSheet` from the room's composer; the
/// room's timeline cards (M-NIGHT-08, M-EVENT-03) are `MovieNightCard` / `FilmEventCard`
/// (`cards.dart`). Signed-out visitors are sent to Welcome by the app's router.
final List<RouteBase> screeningsRoutes = [
  GoRoute(
    path: Paths.nightPattern,
    builder: (context, state) =>
        NightScreen(nightId: state.pathParameters['id']!),
    routes: [
      _night('vote', NightView.vote),
      _night('result', NightView.result),
      _night('countdown', NightView.countdown),
      _night('live', NightView.live),
    ],
  ),
  GoRoute(
    path: Paths.eventPattern,
    builder: (context, state) =>
        EventScreen(eventId: state.pathParameters['id']!),
  ),
  GoRoute(
    path: Paths.newNightPattern,
    builder: (context, state) =>
        CreateNightScreen(roomId: state.pathParameters['room']!),
  ),
  GoRoute(
    path: Paths.newEventPattern,
    builder: (context, state) =>
        CreateEventScreen(roomId: state.pathParameters['room']!),
  ),
];

GoRoute _night(String path, NightView view) => GoRoute(
  path: path,
  builder: (context, state) =>
      NightScreen(nightId: state.pathParameters['id']!, view: view),
);
