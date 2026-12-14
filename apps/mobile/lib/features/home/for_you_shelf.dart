import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'shelf.dart';

const _id = '${ScreenIds.home}.for-you';
const _failedText = 'Something went wrong. Please try again in a moment.';

String _plural(int n, String one, String many) => '$n ${n == 1 ? one : many}';

/// The For you shelf of Home (M-HOME-01.for-you, WBS-10.3, FR-10.1, UC-10.1): films the user
/// has not watched, best first, each with their own predicted rating, "based on" their rating
/// count. With too few ratings it is Popular on Solaris and says how many more films to rate;
/// while the engine cannot answer it is popular films without the hint (FR-10.4,
/// M-HOME-01.popular-fallback). An empty list shows no shelf. Same texts as the web shelf.
class ForYouShelf extends StatefulWidget {
  const ForYouShelf({super.key});

  @override
  State<ForYouShelf> createState() => _ForYouShelfState();
}

class _ForYouShelfState extends State<ForYouShelf> {
  RecommendedFilms? _list;
  bool _loadFailed = false;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      _load();
    }
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    try {
      final list = await api.recommendations.forYou();
      if (mounted) setState(() => _list = list);
    } on Object {
      // A failed call or an answer the client cannot read: the same message.
      if (mounted) setState(() => _loadFailed = true);
    }
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    if (_loadFailed) {
      return Padding(
        padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
        child: Text(
          _failedText,
          style: text.bodyMedium?.copyWith(color: palette.textSecondary),
        ),
      );
    }
    final list = _list;
    if (list == null || list.films.isEmpty) return const SizedBox.shrink();
    final films = list.films.map(ShelfFilm.recommended).toList();
    if (list.source == RecommendationSource.personal) {
      return Shelf(
        id: _id,
        title: 'For you',
        chip: 'Based on ${_plural(list.ratings, 'rating', 'ratings')}',
        films: films,
      );
    }
    return Shelf(
      id: _id,
      title: 'Popular on Solaris',
      films: films,
      hint: list.reason == FallbackReason.tooFewRatings
          ? _RateMoreHint(list.ratingsNeeded)
          : null,
    );
  }
}

/// "Rate 7 more films and this becomes For you." in a card (M-HOME-01.popular-fallback). The
/// design's "Rate films" button waits for the quick-rate screen.
class _RateMoreHint extends StatelessWidget {
  const _RateMoreHint(this.needed);

  final int needed;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final message = needed > 0
        ? 'Rate ${_plural(needed, 'more film', 'more films')} and this becomes For you.'
        : 'Rate a few more films and this becomes For you.';
    return TestId(
      '$_id.hint',
      child: Container(
        padding: const EdgeInsets.all(SolarisSpacing.s3),
        decoration: BoxDecoration(
          color: palette.surface1,
          borderRadius: BorderRadius.circular(SolarisRadius.m),
        ),
        child: Row(
          children: [
            Icon(Icons.auto_awesome, color: palette.warningText),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Text(
                message,
                style: Theme.of(context).textTheme.bodySmall
                    ?.copyWith(color: palette.textSecondary),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
