import 'package:flutter/material.dart';

import '../../api/generated/screenings/models/candidate_source.dart';
import '../../api/generated/screenings/models/movie_night.dart';
import '../../api/generated/screenings/models/vote_input.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'screenings_parts.dart';

/// Swipe voting (M-NIGHT-04, FR-13.5): one candidate at a time; swipe right or tap Yes for
/// "yes", left or No for "no" (NFR-35: the buttons are always there). The live line shows only
/// how many voted, never who voted what (FR-13.6).
class SwipeVotingScreen extends StatefulWidget {
  const SwipeVotingScreen({super.key, required this.id});

  final String id;

  @override
  State<SwipeVotingScreen> createState() => _SwipeVotingScreenState();
}

class _SwipeVotingScreenState extends State<SwipeVotingScreen> {
  MovieNight? _night;
  int _index = 0;
  String? _error;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_night == null) _load();
  }

  Future<void> _load() async {
    try {
      final night = await AppScope.of(context).api.screenings
          .movieNight(id: widget.id);
      if (mounted) setState(() => _night = night);
    } catch (error) {
      if (mounted) setState(() => _error = messageOf(error));
    }
  }

  /// Moves to the next card at once, then sends the vote; a refused vote goes back to its card.
  Future<void> _vote(MovieNight night, int index, bool yes) async {
    setState(() {
      _index = index + 1;
      _error = null;
    });
    try {
      await AppScope.of(context).api.screenings.vote(
        id: night.id,
        film: night.candidates[index].film.id,
        body: VoteInput(yes: yes),
      );
    } catch (error) {
      if (mounted) {
        setState(() {
          _index = index;
          _error = messageOf(error);
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final night = _night;
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    const id = ScreenIds.swipeVoting;
    Widget body;
    if (night == null) {
      body = Center(child: Text(_error ?? 'Loading…'));
    } else {
      final total = night.candidates.length;
      final done = _index >= total;
      body = Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              done ? 'ALL $total VOTED' : 'CANDIDATE ${_index + 1} OF $total',
              style: text.labelMedium,
            ),
            const SizedBox(height: SolarisSpacing.s3),
            Expanded(
              child: done ? _summary(context, night) : _card(context, night),
            ),
            ErrorText(_error),
            Container(
              padding: const EdgeInsets.all(SolarisSpacing.s3),
              decoration: BoxDecoration(
                color: palette.surface1,
                borderRadius: BorderRadius.circular(SolarisRadius.m),
              ),
              child: Text(
                '${night.finishedVoters} of ${night.participantCount} voted · nobody sees who voted what',
              ),
            ),
          ],
        ),
      );
    }
    return TestId(
      id,
      child: Scaffold(
        appBar: AppBar(
          title: Text(night?.title ?? 'Movie Night'),
          leading: IconButton(
            icon: const Icon(Icons.close),
            tooltip: 'Close',
            onPressed: () => Navigator.of(context).maybePop(),
          ),
        ),
        body: body,
      ),
    );
  }

  Widget _card(BuildContext context, MovieNight night) {
    final index = _index;
    final candidate = night.candidates[index];
    final film = candidate.film;
    final text = Theme.of(context).textTheme;
    final source = candidate.source == CandidateSource.suggested
        ? 'Suggested for the group'
        : 'Added by ${candidate.addedBy?.username ?? candidate.addedByName ?? 'a participant'}';
    return Column(
      children: [
        Expanded(
          child: TestId(
            '${ScreenIds.swipeVoting}.card',
            child: Dismissible(
              key: ValueKey('${night.id}-${film.id}-$index'),
              onDismissed: (direction) =>
                  _vote(night, index, direction == DismissDirection.startToEnd),
              child: Card(
                child: Padding(
                  padding: const EdgeInsets.all(SolarisSpacing.s4),
                  child: Column(
                    children: [
                      Expanded(
                        child: Poster(
                          title: film.title,
                          path: film.posterPath,
                          width: SolarisSize.posterLWidth,
                        ),
                      ),
                      const SizedBox(height: SolarisSpacing.s3),
                      Text(
                        film.title,
                        style: text.headlineSmall,
                        textAlign: TextAlign.center,
                      ),
                      Text(filmFacts(film.releaseYear, film.runtimeMinutes)),
                      Text(source, style: text.bodySmall),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
        const SizedBox(height: SolarisSpacing.s3),
        Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            TestId(
              '${ScreenIds.swipeVoting}.card.no',
              child: IconButton.outlined(
                iconSize: SolarisSpacing.s8,
                tooltip: 'Vote no',
                onPressed: () => _vote(night, index, false),
                icon: const Icon(Icons.close),
              ),
            ),
            const SizedBox(width: SolarisSpacing.s8),
            TestId(
              '${ScreenIds.swipeVoting}.card.yes',
              child: IconButton.filled(
                iconSize: SolarisSpacing.s8,
                tooltip: 'Vote yes',
                onPressed: () => _vote(night, index, true),
                icon: const Icon(Icons.check),
              ),
            ),
          ],
        ),
      ],
    );
  }

  Widget _summary(BuildContext context, MovieNight night) => Column(
    mainAxisAlignment: MainAxisAlignment.center,
    children: [
      Text(
        'You voted on every film',
        style: Theme.of(context).textTheme.titleLarge,
      ),
      const SizedBox(height: SolarisSpacing.s2),
      Text(
        'Voting closes ${when(night.votingDeadline)}. You can change a vote until then.',
        textAlign: TextAlign.center,
      ),
      const SizedBox(height: SolarisSpacing.s4),
      TestId(
        '${ScreenIds.swipeVoting}.back',
        child: FilledButton(
          onPressed: () => Navigator.of(context).maybePop(),
          child: const Text('Back to the night'),
        ),
      ),
    ],
  );
}
