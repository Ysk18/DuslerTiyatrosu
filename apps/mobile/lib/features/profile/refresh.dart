import 'package:flutter/widgets.dart';

import '../../core/api/api_error.dart';
import 'data.dart' as data show load;
import 'data.dart' hide load;

/// Reads a screen again when it is shown again: back from a page that covered it, whoever opened
/// that page and however it was left, or back on its tab. Flutter stops the tickers of a covered
/// page and of a hidden tab, which is what this follows. Mix it into the screen's `State`.
mixin ShownAgain<T extends StatefulWidget> on State<T> {
  bool _shown = true;

  /// The screen is on top again: read what may have changed meanwhile.
  void onShownAgain();

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final shown = TickerMode.valuesOf(context).enabled;
    if (shown && !_shown) onShownAgain();
    _shown = shown;
  }
}

/// [next], or what is shown already when the read only failed: a lost connection never takes
/// loaded content away (it stays on the screen while offline). A `404` does.
Load<T> keepShown<T>(Load<T> shown, Load<T> next) =>
    next is Failed<T> && shown is Ready<T> ? shown : next;

/// One page of a paged answer.
typedef PageOf<T> = ({List<T> items, bool hasMore, int total});

/// A paged list of a screen: the diary, a watchlist, someone's lists. Reads belong to the filter
/// they were asked for: an answer that arrives after a newer question is dropped.
class PagedList<T> {
  PagedList(this._changed);

  /// Shows the new state (`setState`, when still mounted).
  final VoidCallback _changed;

  Load<List<T>> items = const Loading();
  bool hasMore = false;
  bool loadingMore = false;
  int total = 0;
  int _pages = 1;
  int _asked = 0;

  /// Reads everything loaded so far again, so coming back from an old entry keeps its place.
  /// [fresh] starts over (another filter): page 1 only, with the skeletons shown. Answers the
  /// error of a failed read; loaded items stay then.
  Future<ApiError?> load(
    Future<PageOf<T>> Function(int page) read, {
    bool fresh = false,
    int minPages = 1,
  }) async {
    final asked = ++_asked;
    if (fresh) {
      _pages = 1;
      items = const Loading();
    }
    loadingMore = false;
    _changed();
    final wanted = _pages > minPages ? _pages : minPages;
    final result = await data.load(() async {
      final all = <T>[];
      for (var page = 1; ; page++) {
        final answer = await read(page);
        all.addAll(answer.items);
        if (page >= wanted || !answer.hasMore || asked != _asked) {
          return (all, answer, page);
        }
      }
    });
    if (asked != _asked) return null;
    switch (result) {
      case Ready(data: (final all, final last, final page)):
        items = Ready(all);
        hasMore = last.hasMore;
        total = last.total;
        _pages = page;
      case Hidden():
        items = const Hidden();
      case Failed(:final error):
        items = keepShown(items, Failed(error));
      case Loading():
        break;
    }
    _changed();
    return result is Failed<(List<T>, PageOf<T>, int)> ? result.error : null;
  }

  /// The list could not be asked at all ([error]); loaded items stay.
  ApiError fail(ApiError error) {
    items = keepShown(items, Failed(error));
    _changed();
    return error;
  }

  /// Reads the next page. Answers the error of a failed read.
  Future<ApiError?> more(Future<PageOf<T>> Function(int page) read) async {
    final loaded = items;
    if (loaded is! Ready<List<T>> || loadingMore) return null;
    final asked = _asked;
    loadingMore = true;
    _changed();
    final result = await data.load(() => read(_pages + 1));
    if (asked != _asked) return null;
    loadingMore = false;
    if (result case Ready(:final data)) {
      items = Ready([...loaded.data, ...data.items]);
      hasMore = data.hasMore;
      total = data.total;
      _pages++;
    }
    _changed();
    return result is Failed<PageOf<T>> ? result.error : null;
  }

  /// Changes the loaded items in place (a film taken off the watchlist).
  void edit(List<T> Function(List<T> items) change, {int removed = 0}) {
    final loaded = items;
    if (loaded is! Ready<List<T>>) return;
    items = Ready(change([...loaded.data]));
    if (total >= removed) total -= removed;
    _changed();
  }
}
