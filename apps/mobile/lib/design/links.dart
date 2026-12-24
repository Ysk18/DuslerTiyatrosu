import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../app/paths.dart';
import '../theme/solaris_theme.dart';
import 'ids.dart';

/// A film shown anywhere opens its page: wrap the poster, title or row in a [FilmLink]. A tap
/// pushes M-FILM-01; screen readers hear a link named "Open <title>" (or [label]).
class FilmLink extends StatelessWidget {
  const FilmLink({
    super.key,
    this.id,
    required this.filmId,
    required this.title,
    required this.child,
    this.label,
    this.onLongPress,
  });

  /// The test id of the link.
  final String? id;

  /// The TMDB film id.
  final int filmId;
  final String title;
  final Widget child;

  /// What screen readers hear instead of "Open <title>" (a poster's "Past Lives, 2023, watched").
  final String? label;

  /// The poster's long-press menu (mobile, C-POSTER-CARD).
  final VoidCallback? onLongPress;

  @override
  Widget build(BuildContext context) => AppLink(
    id: id,
    path: Paths.film(filmId),
    label: label ?? 'Open $title',
    onLongPress: onLongPress,
    child: child,
  );
}

/// A person (cast, crew) opens M-PERSON-01.
class PersonLink extends StatelessWidget {
  const PersonLink({
    super.key,
    this.id,
    required this.personId,
    required this.name,
    required this.child,
    this.label,
  });

  final String? id;

  /// The TMDB person id.
  final int personId;
  final String name;
  final Widget child;
  final String? label;

  @override
  Widget build(BuildContext context) => AppLink(
    id: id,
    path: Paths.person(personId),
    label: label ?? 'Open $name',
    child: child,
  );
}

/// A user opens their cinema (M-PROFILE-01). A blocked, hidden or deleted one shows the "not
/// found" screen there, never here.
class UserLink extends StatelessWidget {
  const UserLink({
    super.key,
    this.id,
    required this.username,
    required this.child,
    this.label,
  });

  final String? id;
  final String username;
  final Widget child;

  /// "Open @username's cinema" unless given.
  final String? label;

  @override
  Widget build(BuildContext context) => AppLink(
    id: id,
    path: Paths.cinema(username),
    label: label ?? "Open @$username's cinema",
    child: child,
  );
}

/// The one way the app links: pushes [path] on tap, dims [child] while pressed and tells screen
/// readers it is a link named [label]. Film, person and user links build on it.
class AppLink extends StatefulWidget {
  const AppLink({
    super.key,
    this.id,
    required this.path,
    required this.label,
    required this.child,
    this.onLongPress,
    this.extra,
    this.keepChildSemantics = false,
  });

  final String? id;
  final String path;
  final String label;
  final Widget child;
  final VoidCallback? onLongPress;

  /// Passed to the route as `extra`.
  final Object? extra;

  /// Keeps the child's own buttons visible to screen readers (a card with actions); the link is
  /// then the card's container node.
  final bool keepChildSemantics;

  @override
  State<AppLink> createState() => _AppLinkState();
}

class _AppLinkState extends State<AppLink> {
  bool _pressed = false;

  void _open() => unawaited(context.push(widget.path, extra: widget.extra));

  void _press(bool pressed) {
    if (_pressed != pressed) setState(() => _pressed = pressed);
  }

  @override
  Widget build(BuildContext context) => withTestId(
    widget.id,
    Semantics(
      link: true,
      label: widget.label,
      container: widget.keepChildSemantics,
      explicitChildNodes: widget.keepChildSemantics,
      excludeSemantics: !widget.keepChildSemantics,
      onTap: _open,
      onLongPress: widget.onLongPress,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: _open,
        onLongPress: widget.onLongPress,
        onTapDown: (_) => _press(true),
        onTapUp: (_) => _press(false),
        onTapCancel: () => _press(false),
        child: AnimatedOpacity(
          opacity: _pressed ? 0.72 : 1,
          duration: context.motion(SolarisMotion.instant),
          child: widget.child,
        ),
      ),
    ),
  );
}
