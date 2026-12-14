import 'package:flutter/material.dart';

import '../../api/generated/profile/models/favorites_request.dart';
import '../../api/generated/profile/models/profile_film_card.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'owner_sheets.dart';
import 'profile_parts.dart';

/// The most favorites a lobby holds: `PUT /api/profiles/me/favorites` takes "at most four
/// films, none twice" (FR-07.2, `domain::MAX_FAVORITES`).
const maxFavorites = 4;

/// Opens the favorites picker over [initial]; `true` when the owner saved.
Future<bool> editFavorites(
  BuildContext context,
  List<ProfileFilmCard> initial,
) async {
  final saved = await Navigator.of(context).push<bool>(
    MaterialPageRoute(
      fullscreenDialog: true,
      builder: (_) => FavoritesScreen(initial: initial),
    ),
  );
  return saved ?? false;
}

/// The favorites picker (M-PROFILE-05, FR-07.2): order with the arrows, remove, add from a
/// search, then save the whole list at once.
class FavoritesScreen extends StatefulWidget {
  const FavoritesScreen({super.key, required this.initial});

  final List<ProfileFilmCard> initial;

  @override
  State<FavoritesScreen> createState() => _FavoritesScreenState();
}

class _FavoritesScreenState extends State<FavoritesScreen> {
  static const _id = ScreenIds.favoritesPicker;

  late var _films = [...widget.initial];
  var _busy = false;
  String? _error;

  bool get _full => _films.length >= maxFavorites;

  Future<void> _add() async {
    final film = await pickFilm(
      context,
      id: '$_id.add-sheet',
      label: 'Add a favorite',
    );
    if (film == null || !mounted) return;
    setState(() {
      if (!_full && !_films.any((other) => other.id == film.id)) {
        _films = [..._films, film];
      }
    });
  }

  Future<void> _save() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await AppScope.of(context).api.profile.setFavorites(
        body: FavoritesRequest(films: [for (final film in _films) film.id]),
      );
      if (mounted) Navigator.of(context).pop(true);
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _error = failureText(
          error,
          "Couldn't save. Your changes are still here. Try again.",
        );
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Favorite films'),
          actions: [
            TestId(
              '$_id.save',
              child: TextButton(
                onPressed: _busy ? null : _save,
                child: Text(_busy ? 'Saving…' : 'Save'),
              ),
            ),
          ],
        ),
        body: ListView(
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          children: [
            for (final (index, film) in _films.indexed)
              TestId(
                '$_id.favorite-${film.id}',
                child: Padding(
                  padding: const EdgeInsets.symmetric(
                    vertical: SolarisSpacing.s1,
                  ),
                  child: Row(
                    children: [
                      SizedBox(
                        width: SolarisSpacing.s6,
                        child: Text(
                          '${index + 1}',
                          style: SolarisText.monoS.copyWith(
                            color: palette.textTertiary,
                          ),
                        ),
                      ),
                      ProfilePoster(film: film, width: SolarisSpacing.s10),
                      const SizedBox(width: SolarisSpacing.s3),
                      Expanded(
                        child: Text(
                          film.title,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                      TestId(
                        '$_id.favorite-${film.id}.up',
                        child: IconButton(
                          tooltip: 'Move up: ${film.title}',
                          onPressed: index == 0
                              ? null
                              : () => setState(
                                  () => _films = moved(_films, index, -1),
                                ),
                          icon: const Icon(Icons.arrow_upward),
                        ),
                      ),
                      TestId(
                        '$_id.favorite-${film.id}.down',
                        child: IconButton(
                          tooltip: 'Move down: ${film.title}',
                          onPressed: index == _films.length - 1
                              ? null
                              : () => setState(
                                  () => _films = moved(_films, index, 1),
                                ),
                          icon: const Icon(Icons.arrow_downward),
                        ),
                      ),
                      TestId(
                        '$_id.favorite-${film.id}.remove',
                        child: IconButton(
                          tooltip: 'Remove favorite: ${film.title}',
                          onPressed: () => setState(
                            () => _films = [
                              for (final other in _films)
                                if (other.id != film.id) other,
                            ],
                          ),
                          icon: const Icon(Icons.close),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            if (_films.isEmpty)
              const EmptyState(
                title: 'No favorites yet',
                text: 'Pick up to four films for your lobby.',
              ),
            const SizedBox(height: SolarisSpacing.s3),
            if (_full)
              Text(
                'Your four are full. Remove one to add another.',
                style: TextStyle(color: palette.textSecondary),
              )
            else
              Align(
                alignment: Alignment.centerLeft,
                child: TestId(
                  '$_id.add',
                  child: OutlinedButton.icon(
                    onPressed: _add,
                    icon: const Icon(Icons.add),
                    label: const Text('Add a favorite'),
                  ),
                ),
              ),
            ErrorLine(_error),
          ],
        ),
      ),
    );
  }
}
