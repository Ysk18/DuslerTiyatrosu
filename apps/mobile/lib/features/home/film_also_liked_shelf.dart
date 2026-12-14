import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../theme/tokens.g.dart';
import 'shelf.dart';

/// The film page's "People who liked this also liked" (M-FILM-01, FR-10.2): films that people
/// who rated this one highly also rated highly, the same list for everyone. Each tile opens its
/// film page. While loading, without films or when the request fails there is no shelf: the
/// rest of the film page does not depend on it.
class FilmAlsoLikedShelf extends StatefulWidget {
  const FilmAlsoLikedShelf({super.key, required this.filmId});

  final int filmId;

  @override
  State<FilmAlsoLikedShelf> createState() => _FilmAlsoLikedShelfState();
}

class _FilmAlsoLikedShelfState extends State<FilmAlsoLikedShelf> {
  List<FilmCard> _films = const [];
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      _load();
    }
  }

  @override
  void didUpdateWidget(FilmAlsoLikedShelf old) {
    super.didUpdateWidget(old);
    if (old.filmId != widget.filmId) {
      setState(() => _films = const []);
      _load();
    }
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    final film = widget.filmId;
    try {
      final answer = await api.recommendations.alsoLiked(filmId: film);
      if (mounted && film == widget.filmId) {
        setState(() => _films = answer.films);
      }
    } on Object {
      // A failed call, an unknown film or an unreadable answer: no shelf, nothing to tell.
    }
  }

  @override
  Widget build(BuildContext context) {
    if (_films.isEmpty) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s8),
      child: Shelf(
        id: '${ScreenIds.film}.also-liked',
        title: 'People who liked this also liked',
        films: _films.map(ShelfFilm.card).toList(),
        onOpen: (film) => context.push(Routes.filmOf(film.id)),
      ),
    );
  }
}
