import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import '../chat/widgets.dart' show ChatAvatar;
import 'data.dart';

/// Opens [location] and keeps the way back (#451): when it is a screen below this one (the
/// room a night was opened from, the night a vote was opened from), goes back to it; otherwise
/// pushes it, so Back returns here. Never `context.go`: the routes outside the tabs are flat, so
/// `go` leaves the screen alone on the stack, with no Back and no bottom bar.
void openWithBack(BuildContext context, String location) {
  final matches = GoRouter.of(context)
      .routerDelegate
      .currentConfiguration
      .matches;
  final below = matches.lastIndexWhere(
    (match) => match.matchedLocation == location,
  );
  if (below < 0 || below == matches.length - 1) {
    context.push(location);
    return;
  }
  // Every match above `below` is one page of the root navigator, where these screens live.
  var above = matches.length - 1 - below;
  Navigator.of(context, rootNavigator: true).popUntil((_) => above-- == 0);
}

/// The room a night or event belongs to, as its screens name it: "Slow Cinema Club", or the
/// other person of a private conversation ("With deniz").
class RoomContext {
  const RoomContext({required this.name, required this.direct, this.other});

  final String name;
  final bool direct;
  final String? other;

  /// "Slow Cinema Club" / "With deniz" / "Private conversation".
  String get label =>
      direct ? (other == null ? 'Private conversation' : 'With $other') : name;
}

/// Reads the room ([api.RoomDetails]); a private conversation names the other person from the
/// room's `other`, or reads its members while the server leaves it out. Throws what the API throws (`404`: not a member, or gone).
Future<RoomContext> loadRoom(AppScope scope, String roomId) async {
  final room = await scope.api.chat.room(room: roomId);
  if (room.kind != api.RoomKind.direct) {
    return RoomContext(name: room.name ?? 'the room', direct: false);
  }
  // The room names the other person (BG-CHAT-06); the members only while it leaves them out.
  String? other = room.other?.username;
  if (other != null) {
    return RoomContext(name: room.name ?? '', direct: true, other: other);
  }
  try {
    final me = scope.session.me?.username;
    final members = await scope.api.chat.members(room: roomId);
    for (final member in members) {
      if (member.user.username != me) other = member.user.username;
    }
  } on Object {
    // The line says "Private conversation" without the name.
  }
  return RoomContext(name: room.name ?? '', direct: true, other: other);
}

/// A missing or hidden night, event or room (M-SYSTEM-01's "Nothing here") inside the screen's
/// own scaffold, so the route keeps its screen id; it never says why.
class ScreeningsNotFound extends StatelessWidget {
  const ScreeningsNotFound({super.key, required this.id, this.title});

  final String id;
  final String? title;

  @override
  Widget build(BuildContext context) => SolarisScaffold(
    id: id,
    appBar: SolarisAppBar(id: id, title: title),
    scrollable: false,
    body: NotFound(id: '$id.not-found', onHome: () => context.go(Paths.home)),
  );
}

/// The screen while it loads: the card and two rows as skeletons.
class ScreeningsSkeleton extends StatelessWidget {
  const ScreeningsSkeleton({super.key});

  @override
  Widget build(BuildContext context) => const Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    children: [
      Skeleton(height: 120),
      SizedBox(height: SolarisSpacing.s6),
      Skeleton.row(),
      Skeleton.row(),
      Skeleton.row(),
    ],
  );
}

/// The display heading of a section ("CANDIDATES") with an optional mono note at the end.
class SectionTitle extends StatelessWidget {
  const SectionTitle(this.text, {super.key, this.aside});

  final String text;
  final String? aside;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: SolarisSpacing.s2),
    child: Row(
      crossAxisAlignment: CrossAxisAlignment.baseline,
      textBaseline: TextBaseline.alphabetic,
      children: [
        Expanded(
          child: Semantics(
            header: true,
            child: DisplayText(text, style: context.type.displayS),
          ),
        ),
        if (aside != null)
          Text(
            aside!.toUpperCase(),
            style: context.type.monoS.copyWith(
              color: context.colors.textSecondary,
            ),
          ),
      ],
    ),
  );
}

/// A small mono label ("PROGRAMME", "WATCH ON").
class MonoLabel extends StatelessWidget {
  const MonoLabel(this.text, {super.key, this.color});

  final String text;
  final Color? color;

  @override
  Widget build(BuildContext context) => Text(
    text.toUpperCase(),
    style: context.type.monoS.copyWith(
      color: color ?? context.colors.textSecondary,
      fontWeight: FontWeight.w600,
    ),
  );
}

/// The programme ticket of a voting night (M-NIGHT-03): when voting closes and when the film
/// starts, with the time left to vote on the stub.
class ProgrammeTicket extends StatelessWidget {
  const ProgrammeTicket({super.key, required this.night, required this.now});

  final api.MovieNight night;
  final DateTime now;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final open = votingOpen(night, now);
    final left = night.votingDeadline.difference(now);
    return TestId(
      'M-NIGHT-03.programme',
      child: Container(
        decoration: BoxDecoration(
          color: colors.surface2,
          borderRadius: BorderRadius.circular(SolarisRadius.ticket),
        ),
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        child: Row(
          children: [
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  MonoLabel('Programme', color: colors.accentText),
                  const SizedBox(height: SolarisSpacing.s2),
                  _ProgrammeLine(
                    icon: Symbols.how_to_vote_rounded,
                    text: open
                        ? 'Voting closes ${dayTime(night.votingDeadline)}'
                        : 'Voting closed ${dayTime(night.votingDeadline)}',
                  ),
                  const SizedBox(height: SolarisSpacing.s1),
                  _ProgrammeLine(
                    icon: Symbols.movie_rounded,
                    text: 'Starts ${dayTime(night.startsAt)}',
                  ),
                ],
              ),
            ),
            if (open) ...[
              const SizedBox(width: SolarisSpacing.s3),
              Container(width: 1, height: 56, color: colors.outlineStrong),
              const SizedBox(width: SolarisSpacing.s3),
              Column(
                children: [
                  Text(
                    shortWait(left),
                    style: type.displayM.copyWith(color: colors.textPrimary),
                  ),
                  Text(
                    'TO VOTE',
                    style: type.monoS.copyWith(color: colors.textSecondary),
                  ),
                ],
              ),
            ],
          ],
        ),
      ),
    );
  }
}

class _ProgrammeLine extends StatelessWidget {
  const _ProgrammeLine({required this.icon, required this.text});

  final IconData icon;
  final String text;

  @override
  Widget build(BuildContext context) => Row(
    crossAxisAlignment: CrossAxisAlignment.start,
    children: [
      Icon(icon, size: 18, color: context.colors.textSecondary),
      const SizedBox(width: SolarisSpacing.s2),
      Expanded(
        child: Text(
          text,
          style: context.type.bodyL.copyWith(color: context.colors.textPrimary),
        ),
      ),
    ],
  );
}

/// A person's avatar: the photo the API gave me a version of, else the initials (#483).
Widget _avatar(api.ScreeningUser user, double size) => ChatAvatar(
  name: user.username,
  username: user.username,
  photoVersion: user.photoVersion,
  size: size,
);

/// Up to six overlapping avatars; the text next to them says how many.
class AvatarRow extends StatelessWidget {
  const AvatarRow({super.key, required this.users, this.max = 6});

  final List<api.ScreeningUser> users;
  final int max;

  @override
  Widget build(BuildContext context) {
    final shown = users.take(max).toList();
    const size = SolarisSize.avatarS;
    return ExcludeSemantics(
      child: SizedBox(
        width: shown.isEmpty ? 0 : size + (shown.length - 1) * (size * 0.7),
        height: size,
        child: Stack(
          children: [
            for (var i = 0; i < shown.length; i++)
              Positioned(
                left: i * size * 0.7,
                child: DecoratedBox(
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    border: Border.all(
                      color: context.colors.surface0,
                      width: 2,
                    ),
                  ),
                  child: _avatar(shown[i], size),
                ),
              ),
          ],
        ),
      ),
    );
  }
}

/// The people of a night or event as links to their cinemas (UI-022): a wrap of chips.
class PeopleWrap extends StatelessWidget {
  const PeopleWrap({
    super.key,
    required this.id,
    required this.users,
    this.creatorId,
    this.voted = const {},
  });

  final String id;
  final List<api.ScreeningUser> users;
  final String? creatorId;

  /// On a Movie Night, the ids of the people who voted on every film (`finished_voter_ids`,
  /// BG-SCR-03, UI-024): a ballot mark beside each, never what they voted.
  final Set<String> voted;

  @override
  Widget build(BuildContext context) {
    final me = AppScope.of(context).session.me?.username;
    return TestId(
      id,
      child: Wrap(
        spacing: SolarisSpacing.s2,
        runSpacing: SolarisSpacing.s2,
        children: [
          for (final user in users)
            _person(
              context,
              '$id.${user.username.toLowerCase().replaceAll(RegExp('[^a-z0-9]+'), '-')}',
              user,
              me,
            ),
        ],
      ),
    );
  }
}

extension on PeopleWrap {
  Widget _person(
    BuildContext context,
    String chipId,
    api.ScreeningUser user,
    String? me,
  ) {
    final chip = UserChip(
      id: chipId,
      username: user.username,
      displayName: user.username == me
          ? '${user.username} (you)'
          : user.username,
      avatar: _avatar(user, SolarisSize.avatarS - 4),
      verified: user.verified,
      size: UserChipSize.s,
      role: user.id == creatorId ? 'Host' : null,
    );
    if (!voted.contains(user.id)) return chip;
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        chip,
        const SizedBox(width: SolarisSpacing.s1),
        TestId(
          '$chipId.voted',
          child: Icon(
            Symbols.how_to_vote_rounded,
            size: 16,
            color: context.colors.successText,
            semanticLabel: '${user.username} voted on every film',
          ),
        ),
      ],
    );
  }
}

/// My vote on a candidate: "Yes", "No", "Not voted" in the colours of the design. With
/// [onTap] it changes the vote (yes, or no after a yes) until the deadline.
class MyVotePill extends StatelessWidget {
  const MyVotePill({
    super.key,
    required this.title,
    required this.vote,
    this.onTap,
    this.busy = false,
  });

  final String title;
  final bool? vote;
  final VoidCallback? onTap;
  final bool busy;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final (
      IconData icon,
      String text,
      Color color,
      Color background,
    ) = switch (vote) {
      true => (
        Symbols.check_rounded,
        'Yes',
        colors.successText,
        colors.successContainer,
      ),
      false => (
        Symbols.close_rounded,
        'No',
        colors.dangerText,
        colors.dangerContainer,
      ),
      null => (
        Symbols.radio_button_unchecked_rounded,
        'Not voted',
        colors.textSecondary,
        colors.surface2,
      ),
    };
    final spoken = switch (vote) {
      true => 'you voted yes',
      false => 'you voted no',
      null => 'not voted',
    };
    return Semantics(
      button: onTap != null,
      label: '$title: $spoken${onTap == null ? '' : '. Change vote'}',
      excludeSemantics: true,
      child: Material(
        color: background,
        borderRadius: BorderRadius.circular(SolarisRadius.full),
        child: InkWell(
          borderRadius: BorderRadius.circular(SolarisRadius.full),
          onTap: busy ? null : onTap,
          child: ConstrainedBox(
            constraints: const BoxConstraints(minHeight: 40),
            child: Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s3,
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(icon, size: 16, color: color),
                  const SizedBox(width: SolarisSpacing.s1),
                  Text(text, style: context.type.labelM.copyWith(color: color)),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// A candidate row: the poster and title (links to the film), the year, where it came from
/// (the adder links to their cinema) and [trailing] (my vote, a pick radio).
class CandidateTile extends StatelessWidget {
  const CandidateTile({
    super.key,
    required this.id,
    required this.candidate,
    this.trailing,
    this.onTap,
  });

  final String id;
  final api.Candidate candidate;
  final Widget? trailing;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final film = candidate.film;
    final source = sourceOf(candidate);
    final row = Padding(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
      child: Row(
        children: [
          FilmLink(
            filmId: film.id,
            title: film.title,
            child: PosterImage(
              posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w92),
              width: 40,
            ),
          ),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                FilmLink(
                  filmId: film.id,
                  title: film.title,
                  child: Text.rich(
                    TextSpan(
                      children: [
                        TextSpan(
                          text: film.title,
                          style: type.titleM.copyWith(
                            color: colors.textPrimary,
                          ),
                        ),
                        if (film.releaseYear != null)
                          TextSpan(
                            text: ' ${film.releaseYear}',
                            style: type.bodyL.copyWith(
                              color: colors.textSecondary,
                            ),
                          ),
                      ],
                    ),
                  ),
                ),
                const SizedBox(height: 2),
                Row(
                  children: [
                    Icon(
                      candidate.source == api.CandidateSource.suggested
                          ? Symbols.auto_awesome_rounded
                          : Symbols.person_rounded,
                      size: 14,
                      color: colors.textTertiary,
                    ),
                    const SizedBox(width: SolarisSpacing.s1),
                    Flexible(
                      child: source.username == null
                          ? Text(
                              source.text,
                              style: type.bodyM.copyWith(
                                color: colors.textTertiary,
                              ),
                            )
                          : UserLink(
                              username: source.username!,
                              child: Text(
                                '${source.text} @${source.username}',
                                style: type.bodyM.copyWith(
                                  color: colors.textTertiary,
                                ),
                              ),
                            ),
                    ),
                  ],
                ),
              ],
            ),
          ),
          if (trailing != null) ...[
            const SizedBox(width: SolarisSpacing.s2),
            trailing!,
          ],
        ],
      ),
    );
    return TestId(
      id,
      child: onTap == null ? row : InkWell(onTap: onTap, child: row),
    );
  }
}

/// "Watch on": the streaming platforms of my country as chips that open the platform's site
/// on the film (FR-13.8); Solaris never plays a film.
class PlatformChips extends StatelessWidget {
  const PlatformChips({
    super.key,
    required this.id,
    required this.platforms,
    required this.country,
  });

  final String id;
  final List<api.PlatformDto> platforms;
  final String country;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return TestId(
      id,
      child: Container(
        padding: const EdgeInsets.all(SolarisSpacing.s3),
        decoration: BoxDecoration(
          color: colors.surface1,
          borderRadius: BorderRadius.circular(SolarisRadius.m),
        ),
        child: platforms.isEmpty
            ? Text(
                'Not on a streaming platform in ${countryLabel(country)} right now.',
                style: context.type.bodyM.copyWith(color: colors.textSecondary),
              )
            : Row(
                children: [
                  const MonoLabel('Watch\non'),
                  const SizedBox(width: SolarisSpacing.s3),
                  Expanded(
                    child: Wrap(
                      spacing: SolarisSpacing.s2,
                      runSpacing: SolarisSpacing.s2,
                      children: [
                        for (final platform in platforms)
                          _PlatformChip(
                            id: '${id.split('.').first}.platform-${platform.key.toLowerCase().replaceAll(RegExp('[^a-z0-9]+'), '-')}',
                            platform: platform,
                          ),
                      ],
                    ),
                  ),
                ],
              ),
      ),
    );
  }
}

class _PlatformChip extends StatelessWidget {
  const _PlatformChip({required this.id, required this.platform});

  final String id;
  final api.PlatformDto platform;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return TestId(
      id,
      child: Semantics(
        link: true,
        label: '${platform.name}, opens outside the app',
        excludeSemantics: true,
        child: Material(
          color: colors.surface2,
          borderRadius: BorderRadius.circular(SolarisRadius.s),
          child: InkWell(
            borderRadius: BorderRadius.circular(SolarisRadius.s),
            onTap: () => unawaited(openOutside(platform.searchUrl)),
            child: ConstrainedBox(
              constraints: const BoxConstraints(
                minHeight: SolarisSize.touchMin,
              ),
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s3,
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      platform.name,
                      style: context.type.labelL.copyWith(
                        color: colors.textPrimary,
                      ),
                    ),
                    const SizedBox(width: SolarisSpacing.s1),
                    Icon(
                      Symbols.open_in_new_rounded,
                      size: 16,
                      color: colors.textSecondary,
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// "Turkey" for `TR` (the design writes Turkey), else the code.
String countryLabel(String code) => switch (code.toUpperCase()) {
  'TR' => 'Turkey',
  'DE' => 'Germany',
  'GB' => 'the United Kingdom',
  'US' => 'the United States',
  'FR' => 'France',
  'NL' => 'the Netherlands',
  _ => code.toUpperCase(),
};

/// Opens [url] outside the app (ticket, festival and platform sites).
Future<void> openOutside(String url) async {
  final uri = Uri.tryParse(url);
  if (uri == null || uri.scheme != 'https') return;
  await launchUrl(uri, mode: LaunchMode.externalApplication);
}

/// The answer of [showCancelSheet]: the cancelled night or event, or the failure the screen
/// handles as before (404 reloads, others a toast).
class _CancelResult<T> {
  const _CancelResult.done(this.value) : error = null;
  const _CancelResult.failed(this.error) : value = null;

  final T? value;
  final Object? error;
}

/// The cancel confirmation of a Movie Night or Film Event (M-NIGHT-03, M-EVENT-02). Only the
/// creator gets "Note · optional" ([withNote], BG-SCR-06): the server refuses a room moderator's
/// note on someone else's night or event, so the moderator sends `{}`. A refused note (the
/// content filter, 400/422) shows under the field and the sheet stays; any other failure closes
/// it and is thrown to the screen. Null when kept.
Future<T?> showCancelSheet<T>(
  BuildContext context, {
  required String id,
  required String title,
  required String text,
  required String confirmLabel,
  required bool withNote,
  required Future<T> Function(api.CancelInput body) send,
}) async {
  final result = await showSolarisSheet<_CancelResult<T>>(
    context: context,
    builder: (_) => _CancelSheet<T>(
      id: id,
      title: title,
      text: text,
      confirmLabel: confirmLabel,
      withNote: withNote,
      send: send,
    ),
  );
  if (result == null) return null;
  final error = result.error;
  if (error != null) throw error;
  return result.value;
}

class _CancelSheet<T> extends StatefulWidget {
  const _CancelSheet({
    required this.id,
    required this.title,
    required this.text,
    required this.confirmLabel,
    required this.withNote,
    required this.send,
  });

  final String id;
  final String title;
  final String text;
  final String confirmLabel;
  final bool withNote;
  final Future<T> Function(api.CancelInput body) send;

  @override
  State<_CancelSheet<T>> createState() => _CancelSheetState<T>();
}

class _CancelSheetState<T> extends State<_CancelSheet<T>> {
  final _note = TextEditingController();
  String? _error;
  bool _sending = false;

  @override
  void dispose() {
    _note.dispose();
    super.dispose();
  }

  Future<void> _confirm() async {
    setState(() {
      _sending = true;
      _error = null;
    });
    try {
      final value = await widget.send(
        cancelBody(widget.withNote ? _note.text : ''),
      );
      if (mounted) Navigator.of(context).pop(_CancelResult<T>.done(value));
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      if (widget.withNote && (failure.status == 400 || failure.status == 422)) {
        setState(() {
          _sending = false;
          _error = failure.message;
        });
      } else {
        Navigator.of(context).pop(_CancelResult<T>.failed(error));
      }
    }
  }

  @override
  Widget build(BuildContext context) => SolarisBottomSheet(
    id: widget.id,
    title: widget.title,
    text: widget.text,
    content: widget.withNote
        ? SolarisTextField(
            id: '${widget.id}.note',
            label: 'Note · optional',
            controller: _note,
            kind: TextFieldKind.multiline,
            minLines: 2,
            maxLines: 4,
            maxLength: cancelNoteMax,
            errorText: _error,
          )
        : null,
    actions: [
      Button(
        id: '${widget.id}.confirm',
        label: widget.confirmLabel,
        variant: ButtonVariant.destructive,
        expand: true,
        loading: _sending,
        onPressed: _sending ? null : () => unawaited(_confirm()),
      ),
      Button.secondary(
        id: '${widget.id}.cancel',
        label: 'Keep it',
        expand: true,
        autofocus: true,
        onPressed: _sending ? null : () => Navigator.of(context).pop(),
      ),
    ],
  );
}

/// A cancel's note, quoted with who wrote it, after an info icon:
/// `"Half of us are sick, next week!" · deniz` (M-NIGHT-08.cancelled, M-EVENT-03.event-cancelled,
/// BG-SCR-06).
class CancelNoteLine extends StatelessWidget {
  const CancelNoteLine({super.key, required this.id, required this.text});

  final String id;
  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return TestId(
      id,
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Padding(
            padding: const EdgeInsets.only(top: 2),
            child: Icon(
              Symbols.info_rounded,
              size: 16,
              color: colors.textSecondary,
            ),
          ),
          const SizedBox(width: SolarisSpacing.s1 + 2),
          Expanded(
            child: Text(
              text,
              style: context.type.labelM.copyWith(color: colors.textSecondary),
            ),
          ),
        ],
      ),
    );
  }
}
