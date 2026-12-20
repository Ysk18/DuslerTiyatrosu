import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import 'diary_format.dart';
import 'diary_widgets.dart';
import 'star_rating.dart';

/// Adds a film to the caller's watchlist or takes it off (FR-08.6), for the film page and film
/// cards. The button changes at once and goes back, with the reason as a toast, if the API
/// refuses.
class WatchlistButton extends StatefulWidget {
  const WatchlistButton({
    super.key,
    required this.filmId,
    required this.onWatchlist,
    this.primary = false,
    this.onChanged,
  });

  /// The component's test id; the button inside is `C-WATCHLIST-BUTTON.toggle`.
  static const id = 'C-WATCHLIST-BUTTON';

  final int filmId;
  final bool onWatchlist;

  /// The page's main action: a filled button.
  final bool primary;
  final ValueChanged<bool>? onChanged;

  @override
  State<WatchlistButton> createState() => _WatchlistButtonState();
}

class _WatchlistButtonState extends State<WatchlistButton> {
  late bool _on = widget.onWatchlist;
  bool _busy = false;

  @override
  void didUpdateWidget(WatchlistButton old) {
    super.didUpdateWidget(old);
    if (old.onWatchlist != widget.onWatchlist || old.filmId != widget.filmId) {
      _on = widget.onWatchlist;
    }
  }

  Future<void> _toggle() async {
    final profile = AppScope.of(context).api.profile;
    final add = !_on;
    setState(() {
      _on = add;
      _busy = true;
    });
    try {
      if (add) {
        await profile.addToWatchlist(filmId: widget.filmId);
      } else {
        await profile.removeFromWatchlist(filmId: widget.filmId);
      }
      if (!mounted) return;
      setState(() => _busy = false);
      widget.onChanged?.call(add);
    } on Exception catch (error) {
      if (!mounted) return;
      setState(() {
        _on = !add;
        _busy = false;
      });
      showToast(
        context,
        failureText(error, "Couldn't change your watchlist. Try again."),
      );
    }
  }

  @override
  Widget build(BuildContext context) => TestId(
    WatchlistButton.id,
    child: TestId(
      '${WatchlistButton.id}.toggle',
      child: (widget.primary ? FilledButton.icon : OutlinedButton.icon)(
        onPressed: _busy ? null : _toggle,
        icon: Icon(_on ? Icons.bookmark : Icons.bookmark_add_outlined),
        label: Text(_on ? 'On your watchlist' : 'Add to watchlist'),
      ),
    ),
  );
}

/// The caller's current rating of a film in half stars (FR-08.2), set or removed at once
/// (FR-08.4). A failed change keeps the old rating and says so.
class RatingControl extends StatefulWidget {
  const RatingControl({
    super.key,
    required this.filmId,
    this.rating,
    this.onChanged,
  });

  /// The component's test id; the stars are `C-RATING-CONTROL.stars-3-5`, the remove button
  /// `C-RATING-CONTROL.clear`.
  static const id = 'C-RATING-CONTROL';

  final int filmId;
  final num? rating;
  final ValueChanged<num?>? onChanged;

  @override
  State<RatingControl> createState() => _RatingControlState();
}

class _RatingControlState extends State<RatingControl> {
  late num? _rating = widget.rating;
  bool _busy = false;

  @override
  void didUpdateWidget(RatingControl old) {
    super.didUpdateWidget(old);
    if (old.rating != widget.rating || old.filmId != widget.filmId) {
      _rating = widget.rating;
    }
  }

  Future<void> _set(num? stars) async {
    final profile = AppScope.of(context).api.profile;
    final before = _rating;
    setState(() {
      _rating = stars;
      _busy = true;
    });
    try {
      if (stars == null) {
        await profile.removeRating(filmId: widget.filmId);
      } else {
        await profile.rate(
          filmId: widget.filmId,
          body: RateRequest(stars: stars),
        );
      }
      if (!mounted) return;
      setState(() => _busy = false);
      widget.onChanged?.call(stars);
    } on Exception catch (error) {
      if (!mounted) return;
      setState(() {
        _rating = before;
        _busy = false;
      });
      showToast(
        context,
        failureText(error, "Couldn't save your rating. Try again."),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final rating = _rating;
    return TestId(
      RatingControl.id,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          StarRating(
            idPrefix: RatingControl.id,
            value: rating,
            enabled: !_busy,
            onChanged: _set,
            onClear: () => _set(null),
          ),
          // `.value.stars-3-5` or `.value.not-rated`, so a test can check the rating shown.
          TestId(
            '${RatingControl.id}.value.'
            '${rating == null ? 'not-rated' : starsElement(rating)}',
            child: Text(
              rating == null
                  ? 'Not rated'
                  : 'Your rating: ${starsNumber(rating)}',
              style: Theme.of(context).textTheme.bodyMedium,
            ),
          ),
        ],
      ),
    );
  }
}

/// The caller's rating and watchlist buttons for one film, loaded from
/// `GET /api/profiles/me/films/{film_id}`, for the film page (`FilmDiaryActions`).
class FilmActions extends StatefulWidget {
  const FilmActions({super.key, required this.filmId, this.unreleased = false});

  /// The component's test id; its Try again button is `C-FILM-ACTIONS.retry`.
  static const id = 'C-FILM-ACTIONS';

  final int filmId;

  /// Not released yet: no rating, and the watchlist is the main action.
  final bool unreleased;

  @override
  State<FilmActions> createState() => _FilmActionsState();
}

class _FilmActionsState extends State<FilmActions> {
  FilmStateDto? _state;
  bool _failed = false;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      _load();
    }
  }

  void _retry() {
    setState(() => _failed = false);
    _load();
  }

  Future<void> _load() async {
    try {
      final state = await AppScope.of(context).api.profile
          .filmState(filmId: widget.filmId);
      if (mounted) setState(() => _state = state);
    } on Exception {
      if (mounted) setState(() => _failed = true);
    }
  }

  @override
  Widget build(BuildContext context) {
    final state = _state;
    final Widget child;
    if (_failed) {
      child = Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          const Text("Couldn't load your rating."),
          TestId(
            '${FilmActions.id}.retry',
            child: TextButton(
              onPressed: _retry,
              child: const Text('Try again'),
            ),
          ),
        ],
      );
    } else if (state == null) {
      child = const Padding(
        padding: EdgeInsets.all(SolarisSpacing.s4),
        child: CircularProgressIndicator(),
      );
    } else {
      child = Wrap(
        alignment: WrapAlignment.center,
        crossAxisAlignment: WrapCrossAlignment.center,
        spacing: SolarisSpacing.s4,
        runSpacing: SolarisSpacing.s2,
        children: [
          if (!widget.unreleased)
            RatingControl(filmId: widget.filmId, rating: state.rating),
          WatchlistButton(
            filmId: widget.filmId,
            onWatchlist: state.onWatchlist,
            primary: widget.unreleased,
          ),
        ],
      );
    }
    return TestId(FilmActions.id, child: child);
  }
}
