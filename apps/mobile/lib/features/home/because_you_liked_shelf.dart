import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import 'shelf.dart';

/// Home's "People who liked X also liked" (M-HOME-01.for-you, FR-10.2): X is a film the user
/// rated highly, a different one each day, and the films are ones they have not watched.
/// Without such a film, or when the request fails, there is no shelf: For you already says
/// when something is wrong.
class BecauseYouLikedShelf extends StatefulWidget {
  const BecauseYouLikedShelf({super.key});

  @override
  State<BecauseYouLikedShelf> createState() => _BecauseYouLikedShelfState();
}

class _BecauseYouLikedShelfState extends State<BecauseYouLikedShelf> {
  BecauseYouLiked? _answer;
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
      final answer = await api.recommendations.becauseYouLiked();
      if (mounted) setState(() => _answer = answer);
    } on Object {
      // A failed call or an unreadable answer: no shelf, nothing to tell.
    }
  }

  @override
  Widget build(BuildContext context) {
    final film = _answer?.film;
    final films = _answer?.films ?? const <FilmCard>[];
    if (film == null || films.isEmpty) return const SizedBox.shrink();
    return Shelf(
      id: '${ScreenIds.home}.also-liked',
      title: 'People who liked ${film.title} also liked',
      titleFilm: film.id,
      films: films.map(ShelfFilm.card).toList(),
    );
  }
}
