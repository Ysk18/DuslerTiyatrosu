import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';

import 'app_scope.dart';

/// What a successful write changed, for the other screens that show it.
enum DataKind {
  /// My rating, watchlist mark, diary entry or review of a film ([DataChange.id] is the film,
  /// `null` when the request does not name it: any film).
  film,

  /// One of my lists or its films ([DataChange.id] is the list, `null` for a new one).
  list,

  /// Somebody I blocked or unblocked ([DataChange.id] is the user).
  block,

  /// My username, country, privacy, photo, name and bio or favorites.
  account,
}

/// One change; see [DataKind] for what [id] names.
@immutable
class DataChange {
  const DataChange(this.kind, [this.id]);

  final DataKind kind;
  final String? id;

  /// Whether this change may concern the film [filmId].
  bool concernsFilm(int filmId) =>
      kind == DataKind.film && (id == null || id == '$filmId');

  @override
  bool operator ==(Object other) =>
      other is DataChange && other.kind == kind && other.id == id;

  @override
  int get hashCode => Object.hash(kind, id);

  @override
  String toString() => 'DataChange(${kind.name}, $id)';
}

/// Tells open screens what a write of another screen changed. It reads the app's own requests
/// ([interceptor], added to the app's Dio like the `ConnectionMonitor`'s), so no screen has to
/// announce anything. Screens listen through [OnDataChange].
class DataChanges {
  final _listeners = <ValueChanged<DataChange>>[];

  /// Calls [listener] for every change; returns the function that stops it.
  VoidCallback listen(ValueChanged<DataChange> listener) {
    _listeners.add(listener);
    return () => _listeners.remove(listener);
  }

  void announce(DataChange change) {
    for (final listener in [..._listeners]) {
      listener(change);
    }
  }

  late final Interceptor interceptor = InterceptorsWrapper(
    onResponse: (response, handler) {
      final request = response.requestOptions;
      final change = changeOf(request.method, request.path);
      if (change != null) announce(change);
      handler.next(response);
    },
  );

  /// The change a successful [method] on [path] made, or `null` when no screen follows it.
  static DataChange? changeOf(String method, String path) {
    if (method == 'GET' || method == 'HEAD') return null;
    final parts = Uri.parse(path).pathSegments;
    if (parts.length < 2 || parts.first != 'api') return null;
    final id = parts.length > 2 ? parts[2] : null;
    return switch (parts[1]) {
      'ratings' || 'watchlist' => DataChange(DataKind.film, id),
      // A diary entry's id says nothing about its film.
      'diary' => const DataChange(DataKind.film),
      'lists' => DataChange(DataKind.list, id),
      'profiles' => const DataChange(DataKind.account),
      'users' when parts.length > 4 && parts[3] == 'blocks' => DataChange(
        DataKind.block,
        parts[4],
      ),
      'users' => const DataChange(DataKind.account),
      _ => null,
    };
  }
}

/// Reloads a screen for what changed **while it was covered** (another screen on top, another
/// tab): mix it into the screen's `State` and override [onDataChanged], which runs once when the
/// screen is shown again. Changes made while the screen is visible are its own (or a sheet's
/// over it): it already handles those itself.
mixin OnDataChange<T extends StatefulWidget> on State<T> {
  VoidCallback? _stopChanges;
  final _pending = <DataChange>{};
  bool _covered = false;

  /// [changes] happened elsewhere while this screen was covered; it is visible now.
  void onDataChanged(Set<DataChange> changes);

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _stopChanges ??= AppScope.maybeOf(context)?.changes?.listen((change) {
      if (_covered) _pending.add(change);
    });
    // The navigator and the tabs turn the tickers of what they cover off.
    _covered = !TickerMode.valuesOf(context).enabled;
    if (_covered || _pending.isEmpty) return;
    final changes = {..._pending};
    _pending.clear();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) onDataChanged(changes);
    });
  }

  @override
  void dispose() {
    _stopChanges?.call();
    super.dispose();
  }
}
