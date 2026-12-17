import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'night_screen.dart';
import 'parts.dart' show countryLabel;

const _id = ScreenIds.swipeVoting;

/// M-NIGHT-04: swipe voting, one candidate at a time (FR-13.5). It opens at the first film
/// without my vote; Yes and No are always visible and a swipe is the shortcut. The live line
/// says how many voted, never who voted what. After the last film: "You voted on every film".
class VoteScreen extends StatefulWidget {
  const VoteScreen({super.key, required this.page});

  final NightPage page;

  @override
  State<VoteScreen> createState() => _VoteScreenState();
}

class _VoteScreenState extends State<VoteScreen> {
  final Map<int, bool> _votes = {};
  late int _index;
  bool _sending = false;

  List<api.Candidate> get _candidates => widget.page.night.candidates;

  @override
  void initState() {
    super.initState();
    final first = _candidates.indexWhere((c) => c.myVote == null);
    _index = first == -1 ? _candidates.length : first;
    for (final c in _candidates) {
      if (c.myVote != null) _votes[c.film.id] = c.myVote!;
    }
  }

  Future<void> _vote(bool yes) async {
    if (_index >= _candidates.length) return;
    final candidate = _candidates[_index];
    setState(() => _sending = true);
    try {
      await AppScope.of(context).api.screenings.vote(
        id: widget.page.night.id,
        film: candidate.film.id,
        body: api.VoteInput(yes: yes),
      );
      if (!mounted) return;
      setState(() {
        _votes[candidate.film.id] = yes;
        _sending = false;
        _index = _next(_index);
      });
      if (_index >= _candidates.length) unawaited(widget.page.onChanged());
    } on DioException catch (error) {
      if (!mounted) return;
      setState(() => _sending = false);
      if (ApiError.from(error).status == 404 ||
          ApiError.from(error).status == 409) {
        await widget.page.onChanged();
        return;
      }
      if (mounted) {
        showToast(context, failureText(error), kind: ToastKind.error);
      }
    }
  }

  /// The next film without my vote after [from], or the end.
  int _next(int from) {
    for (var i = from + 1; i < _candidates.length; i++) {
      if (!_votes.containsKey(_candidates[i].film.id)) return i;
    }
    for (var i = 0; i < from; i++) {
      if (!_votes.containsKey(_candidates[i].film.id)) return i;
    }
    return _candidates.length;
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final page = widget.page;
    final night = page.night;
    final done = _index >= _candidates.length;
    // The night's title, the room under it (M-NIGHT-04, RR-085).
    final roomLine = [page.subtitle, weekdayTime(night.startsAt)].join(' · ');
    return SolarisScaffold(
      id: _id,
      scrollable: false,
      appBar: SolarisAppBar(
        id: _id,
        leading: AppBarLeading.back,
        title: nightName(night),
        subtitle: roomLine,
      ),
      body: Padding(
        padding: const EdgeInsets.fromLTRB(
          SolarisSpacing.s4,
          SolarisSpacing.s2,
          SolarisSpacing.s4,
          SolarisSpacing.s4,
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                Expanded(
                  child: Text(
                    done
                        ? 'ALL ${_candidates.length} VOTED'
                        : 'CANDIDATE ${_index + 1} OF ${_candidates.length}',
                    style: type.monoS.copyWith(
                      color: colors.textSecondary,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
                ExcludeSemantics(
                  child: Row(
                    children: [
                      for (var i = 0; i < _candidates.length; i++)
                        Container(
                          width: 8,
                          height: 8,
                          margin: const EdgeInsets.only(
                            left: SolarisSpacing.s1,
                          ),
                          decoration: BoxDecoration(
                            shape: BoxShape.circle,
                            color: _votes.containsKey(_candidates[i].film.id)
                                ? colors.accentText
                                : i == _index
                                ? colors.textPrimary
                                : colors.outlineStrong,
                          ),
                        ),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Expanded(child: done ? _done(context) : _card(context)),
            const SizedBox(height: SolarisSpacing.s3),
            Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Container(
                  width: 8,
                  height: 8,
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    color: colors.successText,
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Flexible(
                  child: Text(
                    '${night.finishedVoters} of ${night.participantCount} voted · nobody sees who voted what',
                    textAlign: TextAlign.center,
                    style: type.bodyM.copyWith(color: colors.textSecondary),
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _card(BuildContext context) {
    final candidate = _candidates[_index];
    final film = candidate.film;
    final source = sourceOf(candidate);
    // "2014 · 3 h 16 min · Nuri Bilge Ceylan" and "on MUBI in Turkey" from the night's own film
    // details (BG-SCR-07, UI-021); without them, as before.
    final meta = [
      if (film.releaseYear != null) '${film.releaseYear}',
      ?runtime(film.runtimeMinutes),
      ?directorNames(film),
    ].join(' · ');
    final platform = film.platforms.firstOrNull?.name;
    final country = AppScope.of(context).session.me?.country ?? 'TR';
    final added = source.username == null
        ? source.text
        : '${source.text} @${source.username}';
    return LayoutBuilder(
      builder: (context, constraints) {
        // The poster keeps its 2:3 ratio; the buttons (64 + 16) sit under it.
        final posterHeight = constraints.maxHeight - 96;
        final width = (posterHeight * SolarisSize.posterRatio).clamp(
          160.0,
          constraints.maxWidth,
        );
        return Center(
          child: SizedBox(
            width: width,
            child: SwipeCard(
              key: ValueKey(film.id),
              id: '$_id.card',
              filmId: film.id,
              title: film.title,
              posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w500),
              meta: meta.isEmpty ? null : meta,
              addedBy: platform == null
                  ? added
                  : '$added · on $platform in ${countryLabel(country)}',
              vote: _votes[film.id],
              onYes: _sending ? null : () => unawaited(_vote(true)),
              onNo: _sending ? null : () => unawaited(_vote(false)),
            ),
          ),
        );
      },
    );
  }

  Widget _done(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final night = widget.page.night;
    return TestId(
      '$_id.done',
      child: SingleChildScrollView(
        child: Column(
          children: [
            const SizedBox(height: SolarisSpacing.s4),
            Wrap(
              spacing: SolarisSpacing.s2,
              runSpacing: SolarisSpacing.s2,
              alignment: WrapAlignment.center,
              children: [
                for (final c in _candidates)
                  Stack(
                    clipBehavior: Clip.none,
                    children: [
                      PosterImage(
                        posterUrl: tmdbImage(
                          c.film.posterPath,
                          size: TmdbSize.w92,
                        ),
                        width: 52,
                      ),
                      Positioned(
                        right: -4,
                        bottom: -4,
                        child: Container(
                          width: 22,
                          height: 22,
                          decoration: BoxDecoration(
                            shape: BoxShape.circle,
                            color: _votes[c.film.id] == true
                                ? colors.successText
                                : colors.dangerText,
                          ),
                          child: Icon(
                            _votes[c.film.id] == true
                                ? Symbols.check_rounded
                                : Symbols.close_rounded,
                            size: 14,
                            color: colors.surface0,
                          ),
                        ),
                      ),
                    ],
                  ),
              ],
            ),
            const SizedBox(height: SolarisSpacing.s6),
            Semantics(
              header: true,
              child: DisplayText(
                'You voted on every film',
                style: type.displayM,
                textAlign: TextAlign.center,
              ),
            ),
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              'Voting closes ${weekdayTime(night.votingDeadline)}. You can change a vote until then from the candidate list.',
              textAlign: TextAlign.center,
              style: type.bodyL.copyWith(color: colors.textSecondary),
            ),
            const SizedBox(height: SolarisSpacing.s6),
            Button.secondary(
              id: '$_id.room',
              label: 'Back to the room',
              onPressed: () => context.go(Paths.room(night.room)),
            ),
            Button.ghost(
              id: '$_id.candidates',
              label: 'See the candidates',
              onPressed: () => context.go(Paths.night(night.id)),
            ),
          ],
        ),
      ),
    );
  }
}
