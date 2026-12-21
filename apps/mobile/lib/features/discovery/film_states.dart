import 'package:flutter/foundation.dart';

import '../../api/generated/solaris_api.dart' as api;

/// At most this many ids in one `GET /api/profiles/me/films?ids=` (BG-PROF-09).
const filmStatesBatch = 100;

/// The signed-in user's state of the films a discovery screen shows (BG-PROF-09): watched,
/// "Watched 2×", my rating and the watchlist bookmark, read in batches of 100 for the ids not
/// asked yet ([want]), like the web's `useFilmStates`. Until an answer a film has no state and
/// the screen draws it unmarked; a failed batch is asked again on the next [want]. [set] changes
/// one film after an action on the screen (a bookmark).
class FilmStates extends ChangeNotifier {
  FilmStates(this._ask);

  /// `api.profile.filmStates(ids: '1,2,3')`.
  final Future<api.FilmStatesDto> Function(String ids) _ask;
  final Map<int, api.FilmStateItemDto> _items = {};
  final Set<int> _asked = {};
  bool _disposed = false;

  api.FilmStateItemDto? operator [](int filmId) => _items[filmId];

  /// Asks for the states of [ids] not asked yet.
  Future<void> want(Iterable<int> ids) async {
    final missing = [
      for (final id in ids.toSet())
        if (_asked.add(id)) id,
    ];
    await Future.wait([
      for (var start = 0; start < missing.length; start += filmStatesBatch)
        _batch(
          missing.sublist(
            start,
            (start + filmStatesBatch).clamp(0, missing.length),
          ),
        ),
    ]);
  }

  Future<void> _batch(List<int> ids) async {
    try {
      final answer = await _ask(ids.join(','));
      if (_disposed) return;
      for (final item in answer.films) {
        _items[item.filmId] = item;
      }
      notifyListeners();
    } on Object {
      _asked.removeAll(ids);
    }
  }

  /// The film's bookmark changed here.
  void setOnWatchlist(int filmId, bool onWatchlist) {
    final now = _items[filmId];
    _items[filmId] = api.FilmStateItemDto(
      filmId: filmId,
      onWatchlist: onWatchlist,
      rating: now?.rating,
      viewings: now?.viewings ?? 0,
      watched: now?.watched ?? false,
    );
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    super.dispose();
  }
}

/// "Watched 2×" for a rewatched film, "Watched" for one viewing or a rating only, `null` when
/// not watched or unknown.
String? watchedLabel(api.FilmStateItemDto? state) {
  if (state == null || !state.watched) return null;
  return state.viewings > 1 ? 'Watched ${state.viewings}×' : 'Watched';
}
