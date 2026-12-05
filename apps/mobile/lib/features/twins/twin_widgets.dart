import 'package:flutter/material.dart';

import '../../api/generated/matches/models/film_card.dart';
import '../../api/generated/matches/models/user_card.dart';
import '../../theme/solaris_theme.dart';

/// A user's avatar: the first letter of the name (profile photos come with T-07).
class UserAvatar extends StatelessWidget {
  const UserAvatar({super.key, required this.user});

  final UserCard user;

  @override
  Widget build(BuildContext context) => CircleAvatar(
    child: Text(user.username.isEmpty ? '?' : user.username[0].toUpperCase()),
  );
}

/// The user's name with the blue tick of a verified account (FR-03.4).
class UserName extends StatelessWidget {
  const UserName({super.key, required this.user, this.style});

  final UserCard user;
  final TextStyle? style;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisSize: MainAxisSize.min,
    children: [
      Flexible(
        child: Text(
          user.username,
          style: style,
          overflow: TextOverflow.ellipsis,
        ),
      ),
      if (user.verified) ...[
        const SizedBox(width: 4),
        Icon(
          Icons.verified,
          size: 16,
          color: context.palette.verifiedTick,
          semanticLabel: 'Verified',
        ),
      ],
    ],
  );
}

/// The match percent as a pill (`C-MATCH-BADGE`): "87 MATCH", read as "87 percent match".
class MatchBadge extends StatelessWidget {
  const MatchBadge({super.key, required this.percent});

  final int percent;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Semantics(
      label: '$percent percent match',
      excludeSemantics: true,
      child: DecoratedBox(
        decoration: ShapeDecoration(
          shape: const StadiumBorder(),
          color: context.palette.accentContainer,
        ),
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.baseline,
            textBaseline: TextBaseline.alphabetic,
            children: [
              Text(
                '$percent',
                style: theme.textTheme.titleMedium?.copyWith(
                  color: context.palette.accentText,
                ),
              ),
              const SizedBox(width: 4),
              Text(
                'MATCH',
                style: theme.textTheme.labelSmall?.copyWith(
                  color: context.palette.accentText,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// "Aftersun (2022)", or the title alone when the year is unknown.
String filmLabel(FilmCard film) => film.releaseYear == null
    ? film.title
    : '${film.title} (${film.releaseYear})';

/// How many favorites the viewer shares with a twin.
String sharedText(int count) => switch (count) {
  0 => 'No shared favorites yet',
  1 => '1 shared favorite',
  _ => '$count shared favorites',
};
