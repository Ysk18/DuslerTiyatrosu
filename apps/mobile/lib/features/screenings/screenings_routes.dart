import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import 'create_event_screen.dart';
import 'create_night_screen.dart';
import 'film_event_screen.dart';
import 'movie_night_screen.dart';
import 'swipe_voting_screen.dart';

/// The Movie Night and Film Event screens (T-13, T-14). They open above the tabs, from a
/// room's cards or a notification; [root] is the app's root navigator.
List<GoRoute> screeningsRoutes({GlobalKey<NavigatorState>? root}) => [
  GoRoute(
    path: '/movie-nights/:id',
    parentNavigatorKey: root,
    builder: (context, state) =>
        MovieNightScreen(id: state.pathParameters['id']!),
    routes: [
      GoRoute(
        path: 'vote',
        parentNavigatorKey: root,
        builder: (context, state) =>
            SwipeVotingScreen(id: state.pathParameters['id']!),
      ),
    ],
  ),
  GoRoute(
    path: '/film-events/:id',
    parentNavigatorKey: root,
    builder: (context, state) =>
        FilmEventScreen(id: state.pathParameters['id']!),
  ),
  GoRoute(
    path: '/rooms/:room/movie-nights/new',
    parentNavigatorKey: root,
    builder: (context, state) =>
        CreateNightScreen(room: state.pathParameters['room']!),
  ),
  GoRoute(
    path: '/rooms/:room/film-events/new',
    parentNavigatorKey: root,
    builder: (context, state) =>
        CreateEventScreen(room: state.pathParameters['room']!),
  ),
];
