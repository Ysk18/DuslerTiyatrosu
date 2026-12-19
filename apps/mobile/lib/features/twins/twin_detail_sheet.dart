import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/matches/models/film_card.dart';
import '../../api/generated/matches/models/relation.dart';
import '../../api/generated/matches/models/twin_detail.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../home/shelf.dart';
import 'relation_button.dart';
import 'twin_widgets.dart';

/// Opens a twin's detail (M-TWINS-01.sheet) over the list. [onChanged] gets a new relation
/// from the detail's button, so the list can follow.
Future<void> showTwinDetail(
  BuildContext context, {
  required String userId,
  required ValueChanged<Relation> onChanged,
}) => showModalBottomSheet<void>(
  context: context,
  isScrollControlled: true,
  showDragHandle: true,
  builder: (_) => TwinDetailSheet(userId: userId, onChanged: onChanged),
);

/// A twin's detail (FR-09.3): the match, the relation button, the favorites both share and the
/// films the twin loved that the viewer has not seen. The films follow the twin's diary privacy
/// level (UC-09.1 step 4).
class TwinDetailSheet extends StatefulWidget {
  const TwinDetailSheet({
    super.key,
    required this.userId,
    required this.onChanged,
  });

  final String userId;
  final ValueChanged<Relation> onChanged;

  @override
  State<TwinDetailSheet> createState() => _TwinDetailSheetState();
}

class _TwinDetailSheetState extends State<TwinDetailSheet> {
  TwinDetail? _detail;
  String? _failure;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_detail == null && _failure == null) _load();
  }

  Future<void> _load() async {
    try {
      final detail = await AppScope.of(context).api.matches
          .twinDetail(userId: widget.userId);
      if (mounted) setState(() => _detail = detail);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(
        () => _failure = failure.code == 'not_found'
            ? "This person isn't available."
            : 'Something went wrong. Please try again in a moment.',
      );
    }
  }

  /// Closes the sheet and opens the cinema in its place.
  void _visitCinema(String username) {
    final router = GoRouter.of(context);
    Navigator.of(context).pop();
    unawaited(router.push(Routes.cinema(username)));
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context).textTheme;
    final detail = _detail;
    final Widget body;
    if (_failure case final failure?) {
      body = Text(failure);
    } else if (detail == null) {
      body = const Center(child: CircularProgressIndicator());
    } else {
      body = Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          Row(
            children: [
              UserAvatar(user: detail.user),
              const SizedBox(width: 12),
              Expanded(
                child: UserName(user: detail.user, style: theme.titleLarge),
              ),
              MatchBadge(percent: detail.matchPercent),
            ],
          ),
          const SizedBox(height: 16),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              RelationButton(
                user: detail.user,
                relation: detail.relation,
                onChanged: widget.onChanged,
              ),
              // UI-029: the twin's cinema (M-PROFILE-01), not only after a match.
              TestId(
                '${ScreenIds.twinDetail}.visit-cinema',
                child: TextButton.icon(
                  onPressed: () => _visitCinema(detail.user.username),
                  icon: const Icon(Icons.theaters_outlined),
                  label: const Text('Visit cinema'),
                ),
              ),
            ],
          ),
          const SizedBox(height: 16),
          if (detail.filmsHidden)
            Text(
              '${detail.user.username} keeps their diary private, so their '
              "films aren't shown.",
              style: theme.bodyMedium?.copyWith(
                color: context.palette.textSecondary,
              ),
            )
          else ...[
            _FilmSection(
              id: '${ScreenIds.twinDetail}.shared-favorites',
              title: 'Shared favorites',
              films: detail.sharedFavorites,
            ),
            const SizedBox(height: 16),
            _FilmSection(
              id: '${ScreenIds.twinDetail}.loved-unseen',
              title: "They loved, you haven't seen",
              films: detail.lovedUnseen,
            ),
          ],
        ],
      );
    }
    return TestId(
      ScreenIds.twinDetail,
      child: SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(24, 0, 24, 24),
          child: body,
        ),
      ),
    );
  }
}

/// A row of the twin's films as posters, each opening its film page (M-TWINS-01.sheet, UI-030):
/// the Home shelf, so the tiles look and read the same. "None yet." when there are none.
class _FilmSection extends StatelessWidget {
  const _FilmSection({
    required this.id,
    required this.title,
    required this.films,
  });

  /// The shelf's test id; each tile adds the film id (`M-TWINS-01.loved-unseen.<id>`).
  final String id;
  final String title;
  final List<FilmCard> films;

  @override
  Widget build(BuildContext context) {
    if (films.isNotEmpty) {
      return Shelf(
        id: id,
        title: title,
        films: [for (final film in films) ShelfFilm.card(film)],
      );
    }
    final theme = Theme.of(context).textTheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(title, style: theme.titleSmall),
        const SizedBox(height: 8),
        Text(
          'None yet.',
          style: theme.bodyMedium?.copyWith(
            color: context.palette.textSecondary,
          ),
        ),
      ],
    );
  }
}
