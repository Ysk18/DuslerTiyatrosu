import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:share_plus/share_plus.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/connection.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../app/shell_actions.dart';
import '../../core/api/api_config.dart';
import '../../core/api/conversations.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../safety/safety.dart';
import '../../theme/solaris_theme.dart';
import 'about_editor.dart';
import 'favorites_screen.dart';
import 'data.dart';
import 'diary_parts.dart';
import 'parts.dart';
import 'photo.dart';
import 'refresh.dart';
import 'web_handoff.dart';

/// The order of the Watched shelf (`GET /api/profiles/{u}/shelves?sort=`).
enum ShelfSort {
  watched('Date watched', null),
  rating('Rating', 'rating'),
  release('Release year', 'release');

  const ShelfSort(this.label, this.query);

  final String label;
  final String? query;
}

/// A cinema: my own (M-PROFILE-02, the Profile tab when [username] is `null`) or someone
/// else's (M-PROFILE-01). The lobby (photo, name, bio, the four favorites) and the sections it
/// may show: Watchlist, Watched, Lists, Diary. A section the owner's privacy hides answers `404`
/// and is simply missing (SC-02.1); a hidden cinema shows "not found".
class CinemaScreen extends StatefulWidget {
  const CinemaScreen({super.key, this.username});

  /// `null`: the signed-in user's own cinema, the Profile tab.
  final String? username;

  @override
  State<CinemaScreen> createState() => _CinemaScreenState();
}

class _CinemaScreenState extends State<CinemaScreen>
    with OnReconnect, ShownAgain {
  final _scroll = ScrollController();
  final _sectionKeys = {
    'watched': GlobalKey(),
    'diary': GlobalKey(),
    'watchlist': GlobalKey(),
    'lists': GlobalKey(),
  };

  String? _me;
  String? _username;
  Load<LobbyDto> _lobby = const Loading();
  Load<WatchlistPageDto> _watchlist = const Loading();
  Load<ListsPageDto> _lists = const Loading();
  Load<DiaryPageDto> _diaryYear = const Loading();
  Load<TwinDetail> _twin = const Loading();
  ShelfSort _sort = ShelfSort.watched;
  int? _year;
  Relation? _relation;
  bool _relationFailed = false;
  bool _relationBusy = false;
  String? _relationError;
  bool _editing = false;

  /// What edit mode changed and its Save has not sent yet; `null`: nothing.
  AboutText? _newAbout;
  List<ProfileFilmCard>? _newFavorites;
  bool _savingEdit = false;
  bool _started = false;

  /// The Watched shelf, page by page; the answer to an earlier sort or year is dropped.
  late final _shelf = PagedList<ShelfFilmDto>(() {
    if (mounted) setState(() {});
  });

  bool get _owner =>
      _me != null && _username != null && sameUser(_me!, _username!);

  String get _screenId => widget.username == null || _owner
      ? ScreenIds.myCinema
      : ScreenIds.visitedCinema;

  @override
  void initState() {
    super.initState();
    photoUploads.addListener(_uploadChanged);
    entryRestored.addListener(_entryRestored);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      unawaited(_loadAll());
    }
  }

  @override
  void dispose() {
    photoUploads.removeListener(_uploadChanged);
    entryRestored.removeListener(_entryRestored);
    _scroll.dispose();
    super.dispose();
  }

  void _entryRestored() {
    if (mounted) unawaited(_loadAll());
  }

  @override
  void onReconnect() => unawaited(_loadAll());

  @override
  void onShownAgain() => unawaited(_loadAll());

  void _uploadChanged() {
    if (!mounted) return;
    setState(() {});
    final refusal = photoUploads.takeRefusal();
    if (refusal != null && _owner) {
      unawaited(showPhotoRefused(context, refusal, reload: _loadLobby));
    } else if (photoUploads.failed && _owner) {
      unawaited(showUploadFailed(context, reload: _loadLobby));
    }
  }

  /// Reads the lobby and its sections. Answers the error of a lobby that could not be read.
  Future<ApiError?> _loadAll() async {
    try {
      // Read every time: the username can change in the settings.
      _me = await myUsername(context);
    } on DioException {
      // Without the account the page reads as a visitor's.
    }
    if (!mounted) return null;
    final username = widget.username ?? _me;
    if (username == null) {
      const error = ApiError(status: null, code: 'network', message: '');
      setState(() => _lobby = keepShown(_lobby, const Failed(error)));
      return null;
    }
    final before = _username;
    if (before != null && !sameUser(before, username)) {
      // My own cinema under my new name: nothing of the old one is kept.
      _lobby = const Loading();
      _endEdit();
    }
    _username = username;
    final error = await _loadLobby();
    final lobby = _lobby;
    if (error != null || !mounted || lobby is! Ready<LobbyDto>) return error;
    // The lobby says which sections this viewer may open (BG-PROF-01): a hidden one is not
    // asked at all. A lobby with every section false does not know them yet (the contract
    // placeholder): then each section is asked and a 404 leaves it out (SC-02.1).
    final sections = lobby.data.sections;
    final known =
        sections.diary ||
        sections.reviews ||
        sections.lists ||
        sections.watchlist ||
        sections.stats;
    setState(() {
      if (known && !sections.watchlist) _watchlist = const Hidden();
      if (known && !sections.diary) {
        _shelf.items = const Hidden();
        _diaryYear = const Hidden();
      }
      if (known && !sections.lists) _lists = const Hidden();
    });
    await Future.wait([
      if (!known || sections.watchlist) _loadWatchlist(),
      if (!known || sections.diary) ...[_loadShelf(), _loadDiaryYear()],
      if (!known || sections.lists) _loadLists(),
      if (!_owner) _loadVisitor(),
    ]);
    return null;
  }

  SolarisApi get _api => AppScope.of(context).api;

  Future<ApiError?> _loadLobby() async {
    final username = _username;
    if (username == null) return null;
    final result = await load(() => _api.profile.lobby(username: username));
    // The answer about my former username is late.
    if (!mounted || username != _username) return null;
    setState(() => _lobby = keepShown(_lobby, result));
    return result is Failed<LobbyDto> ? result.error : null;
  }

  Future<void> _loadWatchlist() async {
    final result = await load(
      () => _api.profile.watchlist(username: _username!),
    );
    if (mounted) setState(() => _watchlist = keepShown(_watchlist, result));
  }

  /// The films of the chosen sort and year.
  Future<PageOf<ShelfFilmDto>> Function(int page) _shelfReader() {
    final profile = _api.profile;
    final username = _username!;
    final sort = _sort.query;
    final year = _year;
    return (page) async {
      final answer = await profile.shelves(
        username: username,
        sort: sort,
        year: year,
        page: page == 1 ? null : page,
      );
      return (
        items: answer.films,
        hasMore: answer.hasMore,
        total: answer.total,
      );
    };
  }

  Future<void> _loadShelf({bool fresh = false}) =>
      _shelf.load(_shelfReader(), fresh: fresh);

  Future<void> _moreShelf() async {
    final error = await _shelf.more(_shelfReader());
    if (error != null && mounted) {
      showToast(context, error.message, kind: ToastKind.error);
    }
  }

  /// This year's diary, for the Diary row's "212 entries in 2026" (BG-PROF-03).
  Future<void> _loadDiaryYear() async {
    final result = await load(
      () => _api.profile.diary(username: _username!, year: profileClock().year),
    );
    if (mounted) setState(() => _diaryYear = keepShown(_diaryYear, result));
  }

  Future<void> _loadLists() async {
    final result = await load(() => _api.profile.lists(username: _username!));
    if (mounted) setState(() => _lists = keepShown(_lists, result));
  }

  Future<void> _loadVisitor() async {
    final lobby = _lobby;
    if (lobby is! Ready<LobbyDto>) return;
    final userId = lobby.data.id;
    final matches = _api.matches;
    final twin = await load(() => matches.twinDetail(userId: userId));
    Relation? relation;
    var failed = false;
    try {
      // Exact for any visible user; the match lists stop at 200 matches and 100 requests.
      relation = (await matches.relation(userId: userId)).relation;
    } on DioException catch (error) {
      relation = twin is Ready<TwinDetail> ? twin.data.relation : _relation;
      failed = relation == null && ApiError.from(error).status != 404;
    }
    if (!mounted) return;
    setState(() {
      _twin = keepShown(_twin, twin);
      _relation = relation;
      _relationFailed = failed;
    });
  }

  Future<void> _relationCall(Future<Relation> Function() call) async {
    setState(() {
      _relationBusy = true;
      _relationError = null;
    });
    try {
      final next = await call();
      if (mounted) setState(() => _relation = next);
    } on DioException catch (error) {
      if (mounted) {
        setState(() => _relationError = ApiError.from(error).message);
      }
    } finally {
      if (mounted) setState(() => _relationBusy = false);
    }
  }

  Future<void> _message(String userId) async {
    setState(() => _relationBusy = true);
    try {
      final room = await openConversation(AppScope.of(context).api, userId);
      if (mounted) unawaited(context.push(Paths.room(room)));
    } on DioException catch (error) {
      if (mounted) {
        setState(() => _relationError = ApiError.from(error).message);
      }
    } finally {
      if (mounted) setState(() => _relationBusy = false);
    }
  }

  /// The cinema reads itself again when the opened page is left ([onShownAgain]).
  Future<void> _open(String path, {Object? extra}) =>
      context.push(path, extra: extra);

  // ── Edit mode: its Save sends name, bio and favorites, its Cancel drops them. A photo is
  // changed on its own (M-PROFILE-02.uploading-in-edit-mode). ──

  void _endEdit() {
    _editing = false;
    _newAbout = null;
    _newFavorites = null;
  }

  /// The lobby with the changes of edit mode.
  LobbyDto _edited(LobbyDto lobby) {
    final about = _newAbout;
    final favorites = _newFavorites;
    if (about == null && favorites == null) return lobby;
    return LobbyDto(
      accountType: lobby.accountType,
      bio: about == null ? lobby.bio : about.bio,
      displayName: about == null ? lobby.displayName : about.name,
      favorites: favorites ?? lobby.favorites,
      filmCount: lobby.filmCount,
      id: lobby.id,
      listCount: lobby.listCount,
      photoVersion: lobby.photoVersion,
      reviewCount: lobby.reviewCount,
      sections: lobby.sections,
      username: lobby.username,
      verified: lobby.verified,
    );
  }

  Future<void> _editAbout(
    LobbyDto lobby, {
    String? nameError,
    String? bioError,
  }) async {
    if (!_editing) return _open(Paths.profileEdit, extra: lobby);
    final text = await context.push<AboutText>(
      Paths.profileEdit,
      extra: AboutDraft(
        _edited(lobby),
        nameError: nameError,
        bioError: bioError,
      ),
    );
    if (text == null || !mounted) return;
    final same =
        text.name == (lobby.displayName ?? '').trim() &&
        text.bio == (lobby.bio ?? '').trim();
    setState(() => _newAbout = same ? null : text);
  }

  Future<void> _editFavorites(LobbyDto lobby) async {
    if (!_editing) return _open(Paths.favorites, extra: lobby.favorites);
    final films = await context.push<List<ProfileFilmCard>>(
      Paths.favorites,
      extra: FavoritesDraft(_edited(lobby).favorites),
    );
    if (films == null || !mounted) return;
    final same = listEquals(
      [for (final f in films) f.id],
      [for (final f in lobby.favorites) f.id],
    );
    setState(() => _newFavorites = same ? null : films);
  }

  Future<void> _cancelEdit() async {
    final lobby = _lobby;
    if (_savingEdit || lobby is! Ready<LobbyDto>) return;
    final about = _newAbout;
    final fields = [
      if (_newFavorites != null) 'favorites',
      if (about != null && about.name != (lobby.data.displayName ?? '').trim())
        'name',
      if (about != null && about.bio != (lobby.data.bio ?? '').trim()) 'bio',
    ];
    if (fields.isNotEmpty) {
      final last = fields.removeLast();
      final names = fields.isEmpty ? last : '${fields.join(', ')} and $last';
      final discard = await showConfirmation(
        context,
        id: '$_screenId.edit-discard',
        title: 'Discard changes?',
        text: 'You changed your $names. Leave without saving?',
        confirmLabel: 'Discard',
        cancelLabel: 'Keep editing',
      );
      if (!discard || !mounted) return;
    }
    setState(_endEdit);
  }

  Future<void> _saveEdit() async {
    final lobby = _lobby;
    if (lobby is! Ready<LobbyDto>) return;
    final about = _newAbout;
    final favorites = _newFavorites;
    if (about == null && favorites == null) {
      setState(_endEdit);
      return;
    }
    setState(() => _savingEdit = true);
    final api = _api;
    AboutRefusal? refusal;
    try {
      if (about != null) {
        try {
          await sendAbout(api, about);
        } on DioException catch (error) {
          final apiError = ApiError.from(error);
          if (!isRefusal(apiError)) rethrow;
          refusal = await aboutRefusal(
            api,
            text: about,
            saved: aboutOf(lobby.data),
            error: apiError,
          );
        }
        if (refusal == null) _newAbout = null;
      }
      if (refusal == null && favorites != null) {
        await api.profile.setFavorites(
          body: FavoritesRequest(films: [for (final f in favorites) f.id]),
        );
        _newFavorites = null;
      }
      if (!mounted) return;
      if (refusal == null) {
        setState(_endEdit);
        showToast(context, 'Your lobby is saved');
      }
    } on DioException catch (error) {
      if (mounted) {
        showToast(context, ApiError.from(error).message, kind: ToastKind.error);
      }
    } finally {
      // What was saved shows as saved, also after a failure half way.
      if (mounted) await _loadLobby();
      if (mounted) setState(() => _savingEdit = false);
    }
    // The refused text opens again with its reason.
    if (refusal != null && mounted) {
      final now = _lobby;
      await _editAbout(
        now is Ready<LobbyDto> ? now.data : lobby.data,
        nameError: refusal.nameError,
        bioError: refusal.bioError,
      );
    }
  }

  /// Pull to refresh: a failure says why, what is loaded stays.
  Future<void> _refresh() async {
    final error = await _loadAll();
    if (error != null && mounted) {
      showToast(context, error.message, kind: ToastKind.error);
    }
  }

  void _jump(String section) {
    final target = _sectionKeys[section]?.currentContext;
    if (target != null) {
      unawaited(
        Scrollable.ensureVisible(
          target,
          duration: context.motion(SolarisMotion.base),
          alignment: 0.05,
        ),
      );
    }
  }

  Future<Uint8List?> _currentPhoto() async {
    final lobby = _lobby;
    if (lobby is! Ready<LobbyDto> || lobby.data.photoVersion == null) {
      return null;
    }
    try {
      final data = await AppScope.of(context).api.profile
          .photo(username: lobby.data.username, v: lobby.data.photoVersion);
      return Uint8List.fromList(data);
    } on DioException {
      return null;
    }
  }

  Future<void> _changePhoto(LobbyDto lobby) => changePhoto(
    context,
    hasPhoto: lobby.photoVersion != null,
    reload: _loadLobby,
    currentPhoto: _currentPhoto,
  );

  Future<void> _pickSort() async {
    final sort = await _choose<ShelfSort>(
      id: '$_screenId.shelf-sort',
      title: 'Sort watched films',
      options: [for (final s in ShelfSort.values) (s, s.label)],
      current: _sort,
    );
    if (sort == null || sort == _sort) return;
    setState(() {
      _sort = sort;
    });
    await _loadShelf(fresh: true);
  }

  Future<void> _pickYear() async {
    int? first;
    try {
      first = await firstDiaryYear(_api, _username!);
    } on DioException {
      // The last years are offered then.
    }
    if (!mounted) return;
    final year = await _choose<int>(
      id: '$_screenId.shelf-year',
      title: 'Watched in',
      options: [(0, 'All years'), for (final y in diaryYears(first)) (y, '$y')],
      current: _year ?? 0,
    );
    if (year == null) return;
    final next = year == 0 ? null : year;
    if (next == _year) return;
    setState(() {
      _year = next;
    });
    await _loadShelf(fresh: true);
  }

  Future<T?> _choose<T>({
    required String id,
    required String title,
    required List<(T, String)> options,
    required T current,
  }) => showSolarisSheet<T>(
    context: context,
    builder: (sheet) => SolarisBottomSheet(
      id: id,
      title: title,
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          for (final (value, label) in options)
            _ChoiceRow(
              label: label,
              selected: value == current,
              onTap: () => Navigator.of(sheet).pop(value),
            ),
        ],
      ),
    ),
  );

  Future<void> _share(LobbyDto lobby) async {
    final link = Uri.parse(ApiConfig.webBaseUrl())
        .resolve(Paths.cinema(lobby.username));
    await SharePlus.instance.share(ShareParams(uri: link));
  }

  @override
  Widget build(BuildContext context) {
    final lobby = _lobby;
    final id = _screenId;
    return switch (lobby) {
      Loading() => SolarisScaffold(
        id: id,
        appBar: _bar(null),
        body: const _LobbySkeleton(),
      ),
      // My own cinema always exists: a 404 there is a failure to read it, with Settings kept.
      Hidden() when widget.username != null => HiddenScreen(id: id),
      Hidden() || Failed() => SolarisScaffold(
        id: id,
        appBar: _bar(null),
        scrollable: false,
        body: ErrorState(id: '$id.error-state', onRetry: _loadAll),
      ),
      Ready(data: final data) => PopScope(
        canPop: !(_owner && _editing),
        onPopInvokedWithResult: (didPop, _) {
          if (!didPop) unawaited(_cancelEdit());
        },
        child: _page(data),
      ),
    };
  }

  PreferredSizeWidget _bar(LobbyDto? lobby) {
    final id = _screenId;
    final tab = widget.username == null;
    if (_owner && _editing) {
      return SolarisAppBar(
        id: id,
        leading: AppBarLeading.none,
        titleWidget: TextButton(
          key: ValueKey('$id.edit-cancel'),
          onPressed: () => unawaited(_cancelEdit()),
          child: Text(
            'Cancel',
            style: context.type.labelL.copyWith(
              color: context.colors.textPrimary,
              fontSize: 15,
            ),
          ),
        ),
        trailing: Button.primary(
          id: '$id.edit-save',
          label: 'Save',
          loading: _savingEdit,
          loadingLabel: 'Saving',
          onPressed: _saveEdit,
        ),
      );
    }
    if (_owner || (tab && lobby == null)) {
      return SolarisAppBar(
        id: id,
        title: 'My cinema',
        leading: tab ? AppBarLeading.none : null,
        actions: [
          if (lobby != null)
            // On a narrow phone the labelled button would crowd the title.
            if (MediaQuery.sizeOf(context).width >= 430)
              Padding(
                padding: const EdgeInsets.only(right: SolarisSpacing.s1),
                child: Button.secondary(
                  id: '$id.edit-cinema',
                  label: 'Edit cinema',
                  icon: Symbols.edit_rounded,
                  onPressed: () => setState(() => _editing = true),
                ),
              )
            else
              AppBarAction(
                id: '$id.edit-cinema',
                icon: Symbols.edit_rounded,
                label: 'Edit cinema',
                onPressed: () => setState(() => _editing = true),
              ),
          if (lobby != null)
            AppBarAction(
              id: '$id.share',
              icon: Symbols.ios_share_rounded,
              label: 'Share cinema',
              onPressed: () => unawaited(_share(lobby)),
            ),
          SettingsAction(screenId: id),
          if (tab) NotificationsBell(screenId: id),
        ],
      );
    }
    final name = lobby?.displayName?.trim();
    final first = name == null || name.isEmpty
        ? lobby?.username
        : name.split(RegExp(r'\s+')).first;
    return SolarisAppBar(
      id: id,
      title: first == null ? null : "$first's cinema",
      actions: [
        if (lobby != null)
          SafetyMenuButton(
            id: '$id.more',
            target: ReportTarget.user(id: lobby.id, username: lobby.username),
            items: [
              SafetyMenuItem(
                id: '$id.more.share',
                icon: Symbols.ios_share_rounded,
                label: 'Share cinema',
                onSelected: () => unawaited(_share(lobby)),
              ),
            ],
            onBlocked: () {
              if (Navigator.of(context).canPop()) {
                Navigator.of(context).pop();
              } else {
                context.go(Paths.home);
              }
            },
          ),
      ],
    );
  }

  Widget _page(LobbyDto saved) {
    final lobby = _edited(saved);
    final id = _screenId;
    final owner = _owner;
    final sections = <Widget>[];
    final watchlist = _watchlist;
    final shelf = _shelf.items;
    final lists = _lists;

    // In the order the sections come below (RR-079): the watchlist shelf, the watched shelf,
    // the lists, then the diary row.
    final chips = <(String, String)>[
      // Someone else's empty watchlist has no section, so no tab either (M-PROFILE-01).
      if (watchlist is Failed<WatchlistPageDto> ||
          (owner && watchlist is! Hidden<WatchlistPageDto>) ||
          (watchlist is Ready<WatchlistPageDto> &&
              watchlist.data.films.isNotEmpty))
        ('watchlist', 'Watchlist'),
      if (shelf is! Hidden<List<ShelfFilmDto>>) ('watched', 'Watched'),
      if (lists is! Hidden<ListsPageDto> &&
          (owner ||
              (lists is Ready<ListsPageDto> && lists.data.lists.isNotEmpty)))
        ('lists', 'Lists'),
      if (shelf is! Hidden<List<ShelfFilmDto>>) ('diary', 'Diary'),
    ];

    sections.add(
      _Header(
        id: id,
        lobby: lobby,
        owner: owner,
        editing: _editing,
        uploading: owner && photoUploads.uploading,
        // A photo that did not go up is not my photo; Change photo offers it again.
        pending: owner && !photoUploads.failed ? photoUploads.bytes : null,
        onPhoto: owner ? () => unawaited(_changePhoto(lobby)) : null,
        onAbout: owner ? () => unawaited(_editAbout(saved)) : null,
        visitor: owner ? null : _visitorPart(lobby),
      ),
    );
    if (chips.isNotEmpty) {
      sections.add(
        Padding(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            SolarisSpacing.s1,
            SolarisSpacing.s4,
            SolarisSpacing.s3,
          ),
          child: _SectionIndex(id: id, sections: chips, onTap: _jump),
        ),
      );
    }

    final favorites = _Favorites(
      id: id,
      films: lobby.favorites,
      owner: owner,
      editing: _editing,
      onEdit: () => unawaited(_editFavorites(saved)),
      onSetUp: () => setState(() => _editing = true),
    );
    if (owner || lobby.favorites.isNotEmpty) sections.add(favorites);

    if (owner) {
      sections.add(
        Padding(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            SolarisSpacing.s4,
            SolarisSpacing.s4,
            0,
          ),
          child: YearInFilmCard(id: '$id.year-in-film'),
        ),
      );
    }

    // Watchlist shelf.
    if (watchlist case Ready(:final data)) {
      if (data.films.isNotEmpty) {
        sections.add(
          KeyedSubtree(
            key: _sectionKeys['watchlist'],
            child: _PosterShelf(
              id: '$id.watchlist-shelf',
              title: 'Watchlist',
              trailing: QuietLink(
                id: '$id.watchlist-see-all',
                label: 'Newest first · See all',
                semanticLabel: 'See all of the watchlist',
                onTap: () =>
                    unawaited(_open(Paths.watchlist(owner ? null : _username))),
              ),
              // Unreleased films carry "Coming soon · {date}" (BG-PROF-04, UI-161).
              height: data.films.any((f) => comingSoon(f) != null) ? 214 : 156,
              films: [
                for (final film in data.films)
                  Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      PosterCard(
                        id: '$id.watchlist-${film.id}',
                        filmId: film.id,
                        title: film.title,
                        year: film.releaseYear,
                        posterUrl: tmdbImage(film.posterPath),
                        size: PosterSize.grid,
                        caption: true,
                      ),
                      if (comingSoon(film) case final soon?) ...[
                        const SizedBox(height: SolarisSpacing.s1),
                        ComingSoonLabel(
                          id: '$id.watchlist-${film.id}.soon',
                          soon: soon,
                        ),
                      ],
                    ],
                  ),
              ],
            ),
          ),
        );
      } else if (owner) {
        sections.add(
          KeyedSubtree(
            key: _sectionKeys['watchlist'],
            child: const _HintCard(
              icon: Symbols.bookmark_rounded,
              title: 'Add films you want to watch',
              text:
                  'Your watchlist shows here, newest first. Unreleased films get '
                  'their release date.',
            ),
          ),
        );
      }
    } else if (watchlist is Failed<WatchlistPageDto>) {
      sections.add(
        KeyedSubtree(
          key: _sectionKeys['watchlist'],
          child: _SectionFailed(
            id: '$id.watchlist-error',
            onRetry: _loadWatchlist,
          ),
        ),
      );
    }

    // Watched shelf.
    if (shelf is! Hidden<List<ShelfFilmDto>>) {
      sections.add(
        KeyedSubtree(
          key: _sectionKeys['watched'],
          child: _WatchedShelf(
            id: id,
            shelf: shelf,
            hasMore: _shelf.hasMore,
            loadingMore: _shelf.loadingMore,
            onMore: _moreShelf,
            owner: owner,
            sort: _sort,
            year: _year,
            onSort: _pickSort,
            onYear: _pickYear,
            onRetry: _loadShelf,
          ),
        ),
      );
    }

    // Lists.
    if (lists case Ready(:final data)) {
      if (owner || data.lists.isNotEmpty) {
        sections.add(
          KeyedSubtree(
            key: _sectionKeys['lists'],
            child: _ListsSection(
              id: id,
              page: data,
              owner: owner,
              onNew: () => unawaited(_open(Paths.newList)),
              onSeeAll: () => unawaited(_open(Paths.lists(_username!))),
            ),
          ),
        );
      }
    } else if (lists is Failed<ListsPageDto>) {
      sections.add(
        KeyedSubtree(
          key: _sectionKeys['lists'],
          child: _SectionFailed(id: '$id.lists-error', onRetry: _loadLists),
        ),
      );
    }

    // Diary and Watchlist entries, with their totals (BG-PROF-03).
    final rows = <Widget>[
      if (shelf is! Hidden<List<ShelfFilmDto>>)
        EntryRow(
          id: '$id.diary',
          icon: Symbols.menu_book_rounded,
          label: 'Diary',
          detail: _diaryDetail(),
          onTap: () => unawaited(_open(Paths.diary(owner ? null : _username))),
        ),
      if (watchlist is! Hidden<WatchlistPageDto>)
        EntryRow(
          id: '$id.watchlist',
          icon: Symbols.bookmark_rounded,
          label: 'Watchlist',
          detail: _watchlistDetail(),
          divider: shelf is! Hidden<List<ShelfFilmDto>>,
          onTap: () =>
              unawaited(_open(Paths.watchlist(owner ? null : _username))),
        ),
    ];
    if (rows.isNotEmpty) {
      sections.add(
        KeyedSubtree(
          key: _sectionKeys['diary'],
          child: Padding(
            padding: const EdgeInsets.fromLTRB(
              SolarisSpacing.s4,
              SolarisSpacing.s5,
              SolarisSpacing.s4,
              0,
            ),
            child: ClipRRect(
              borderRadius: BorderRadius.circular(SolarisRadius.l - 2),
              child: ColoredBox(
                color: context.colors.surface1,
                child: Column(children: rows),
              ),
            ),
          ),
        ),
      );
    }

    return SolarisScaffold(
      id: id,
      appBar: _bar(lobby),
      padding: SolarisScaffold.bleed.copyWith(top: 0),
      scrollController: _scroll,
      onRefresh: _refresh,
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: sections,
      ),
    );
  }

  /// "212 entries in 2026", when this year's total is known.
  String? _diaryDetail() {
    final diary = _diaryYear;
    if (diary is! Ready<DiaryPageDto>) return null;
    final page = diary.data;
    final total = knownTotal(
      page.total,
      shown: page.entries.length,
      hasMore: page.hasMore,
    );
    if (total == null || total == 0) return null;
    return '${countOf(total, 'entry', 'entries')} in ${profileClock().year}';
  }

  /// "27 films · 4 unreleased": the total, and the unreleased films when every film is read.
  String? _watchlistDetail() {
    final watchlist = _watchlist;
    if (watchlist is! Ready<WatchlistPageDto>) return null;
    final page = watchlist.data;
    final total = knownTotal(
      page.total,
      shown: page.films.length,
      hasMore: page.hasMore,
    );
    if (total == null || total == 0) return null;
    final films = countOf(total, 'film');
    if (page.hasMore) return films;
    final unreleased = page.films.where((f) => comingSoon(f) != null).length;
    return unreleased == 0 ? films : '$films · $unreleased unreleased';
  }

  Widget _visitorPart(LobbyDto lobby) {
    final twin = _twin;
    final relation = _relation;
    final userId = lobby.id;
    final matches = AppScope.of(context).api.matches;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (twin case Ready(:final data)) ...[
          const SizedBox(height: SolarisSpacing.s3),
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              MatchBadge(
                id: '$_screenId.match',
                percent: data.matchPercent,
                kind: MatchBadgeKind.ring,
                size: 44,
              ),
              const SizedBox(width: SolarisSpacing.s3),
              Flexible(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      relation == Relation.matched
                          ? 'Film twins'
                          : 'Taste match',
                      style: context.type.labelL,
                    ),
                    if (data.sharedFavorites.isNotEmpty)
                      Text(
                        countOf(data.sharedFavorites.length, 'shared favorite'),
                        style: context.type.bodyM.copyWith(
                          color: context.colors.textSecondary,
                        ),
                      ),
                  ],
                ),
              ),
            ],
          ),
        ],
        if (relation != null) ...[
          const SizedBox(height: SolarisSpacing.s4),
          RelationButton(
            relation: relation,
            name: lobby.username,
            size: RelationButtonSize.l,
            busy: _relationBusy,
            error: _relationError,
            onSend: () => _relationCall(() async {
              final sent = await matches.sendRequest(
                body: NewMatchRequest(userId: userId),
              );
              return sent.outcome == MatchRequestResult.matched
                  ? Relation.matched
                  : Relation.requestSent;
            }),
            onWithdraw: () => _relationCall(() async {
              await matches.withdrawRequest(userId: userId);
              return Relation.none;
            }),
            onAccept: () => _relationCall(() async {
              await matches.approveRequest(userId: userId);
              return Relation.matched;
            }),
            onDecline: () => _relationCall(() async {
              await matches.declineRequest(userId: userId);
              return Relation.none;
            }),
            onMessage: () => unawaited(_message(userId)),
          ),
        ] else if (_relationFailed)
          _SectionFailed(
            id: '$_screenId.relation-error',
            onRetry: _loadVisitor,
          ),
      ],
    );
  }
}

/// The cinema's sections in one row of equal tabs; a tap scrolls to the section.
class _SectionIndex extends StatelessWidget {
  const _SectionIndex({
    required this.id,
    required this.sections,
    required this.onTap,
  });

  final String id;
  final List<(String, String)> sections;
  final ValueChanged<String> onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return Container(
      decoration: BoxDecoration(
        color: colors.surface1,
        borderRadius: BorderRadius.circular(SolarisRadius.full),
        border: Border.all(color: colors.outlineSubtle),
      ),
      child: Row(
        children: [
          for (final (key, label) in sections)
            Expanded(
              child: withTestId(
                '$id.tab-$key',
                Semantics(
                  button: true,
                  label: 'Go to $label',
                  excludeSemantics: true,
                  onTap: () => onTap(key),
                  child: InkWell(
                    borderRadius: BorderRadius.circular(SolarisRadius.full),
                    onTap: () => onTap(key),
                    child: SizedBox(
                      height: SolarisSize.touchMin - 4,
                      child: Center(
                        child: Text(
                          label,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: context.type.labelL.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}

class _ChoiceRow extends StatelessWidget {
  const _ChoiceRow({
    required this.label,
    required this.selected,
    required this.onTap,
  });

  final String label;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => Semantics(
    selected: selected,
    button: true,
    label: label,
    excludeSemantics: true,
    onTap: onTap,
    child: InkWell(
      onTap: onTap,
      child: ConstrainedBox(
        constraints: const BoxConstraints(minHeight: 52),
        child: Row(
          children: [
            Expanded(
              child: Text(
                label,
                style: context.type.bodyL.copyWith(
                  color: selected ? context.colors.accentText : null,
                ),
              ),
            ),
            if (selected)
              Icon(Symbols.check_rounded, color: context.colors.accentText),
          ],
        ),
      ),
    ),
  );
}

class _LobbySkeleton extends StatelessWidget {
  const _LobbySkeleton();

  @override
  Widget build(BuildContext context) => const Column(
    children: [
      SizedBox(height: SolarisSpacing.s4),
      Skeleton(width: 88, height: 88),
      SizedBox(height: SolarisSpacing.s4),
      Skeleton(width: 180, height: 28),
      SizedBox(height: SolarisSpacing.s6),
      Skeleton(height: 180),
      SizedBox(height: SolarisSpacing.s4),
      Skeleton.row(),
      Skeleton.row(),
    ],
  );
}

/// Photo, name, @username and bio, centred under the curtain's glow; the owner's photo and name
/// are buttons (dashed while editing).
class _Header extends StatelessWidget {
  const _Header({
    required this.id,
    required this.lobby,
    required this.owner,
    required this.editing,
    required this.uploading,
    required this.pending,
    required this.onPhoto,
    required this.onAbout,
    required this.visitor,
  });

  final String id;
  final LobbyDto lobby;
  final bool owner;
  final bool editing;
  final bool uploading;
  final Uint8List? pending;
  final VoidCallback? onPhoto;
  final VoidCallback? onAbout;
  final Widget? visitor;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final name = lobby.displayName?.trim().isNotEmpty ?? false
        ? lobby.displayName!.trim()
        : lobby.username;
    final bio = lobby.bio?.trim() ?? '';
    Widget photo = ProfilePhoto(
      id: '$id.photo',
      username: lobby.username,
      name: name,
      version: lobby.photoVersion,
      owner: owner,
      bytes: pending,
      ring: owner ? colors.accentFill : colors.outlineStrong,
    );
    photo = Stack(
      clipBehavior: Clip.none,
      alignment: Alignment.center,
      children: [
        photo,
        if (uploading) const UploadRing(size: 108),
        if (owner && editing)
          Positioned(
            right: -4,
            bottom: -4,
            child: Container(
              width: 36,
              height: 36,
              decoration: BoxDecoration(
                color: colors.accentFill,
                shape: BoxShape.circle,
                border: Border.all(color: colors.surface0, width: 3),
              ),
              child: Icon(
                Symbols.photo_camera_rounded,
                size: 18,
                color: colors.accentOnFill,
              ),
            ),
          ),
      ],
    );
    if (onPhoto != null) {
      photo = withTestId(
        '$id.change-photo',
        Semantics(
          button: true,
          label: 'Change your profile photo',
          onTap: onPhoto,
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: onPhoto,
            child: photo,
          ),
        ),
      );
    }

    Widget about = Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Flexible(
              child: withTestId(
                '$id.name',
                DisplayText(
                  name,
                  textAlign: TextAlign.center,
                  style: type.displayM,
                ),
              ),
            ),
            if (lobby.verified) ...[
              const SizedBox(width: SolarisSpacing.s1 + 2),
              BlueTick(
                id: '$id.verified',
                size: 20,
                explainFor: lobby.username,
                accountType: lobby.accountType,
              ),
            ],
            if (owner && editing) ...[
              const SizedBox(width: SolarisSpacing.s1 + 2),
              Icon(Symbols.edit_rounded, size: 18, color: colors.accentText),
            ],
          ],
        ),
        // The type label under the name, like a credential (BG-PROF-02,
        // M-PROFILE-01.verified-cinema-profile).
        if (lobby.verified && lobby.accountType != null) ...[
          const SizedBox(height: SolarisSpacing.s2),
          _AccountTypeBadge(id: '$id.account-type', type: lobby.accountType!),
        ],
        const SizedBox(height: SolarisSpacing.s1),
        withTestId(
          '$id.username',
          Text(
            '@${lobby.username}',
            style: type.bodyM.copyWith(color: colors.textTertiary),
          ),
        ),
        if (_counts(lobby) case final counts?) ...[
          const SizedBox(height: 2),
          withTestId(
            '$id.counts',
            Text(
              counts.toUpperCase(),
              semanticsLabel: counts,
              textAlign: TextAlign.center,
              style: type.monoS.copyWith(
                color: colors.textSecondary,
                letterSpacing: 0.9,
              ),
            ),
          ),
        ],
        // The owner sees where the bio goes (FR-07.1); a visitor sees no empty line.
        if (bio.isNotEmpty || owner) ...[
          const SizedBox(height: SolarisSpacing.s1),
          withTestId(
            '$id.bio',
            Text(
              bio.isEmpty ? 'Add a line about your taste' : bio,
              textAlign: TextAlign.center,
              style: type.bodyM.copyWith(
                color: bio.isEmpty ? colors.textTertiary : colors.textSecondary,
              ),
            ),
          ),
        ],
      ],
    );
    about = Padding(
      padding: const EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s3,
        vertical: SolarisSpacing.s2,
      ),
      child: about,
    );
    if (owner && editing) {
      about = CustomPaint(
        painter: DashedFramePainter(
          color: colors.accentText,
          radius: SolarisRadius.s + 2,
        ),
        child: about,
      );
    }
    if (onAbout != null) {
      about = withTestId(
        '$id.edit-about',
        Semantics(
          button: true,
          label: 'Edit name and bio',
          child: InkWell(
            onTap: onAbout,
            borderRadius: BorderRadius.circular(SolarisRadius.s + 2),
            child: about,
          ),
        ),
      );
    }

    return Container(
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s2,
        SolarisSpacing.s4,
        SolarisSpacing.s3,
      ),
      decoration: BoxDecoration(
        gradient: RadialGradient(
          center: Alignment.topCenter,
          radius: 1.1,
          colors: [
            colors.accentFill.withValues(alpha: 0.26),
            colors.accentFill.withValues(alpha: 0),
          ],
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Center(child: photo),
          const SizedBox(height: SolarisSpacing.s2),
          Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 320),
              child: about,
            ),
          ),
          ?visitor,
        ],
      ),
    );
  }
}

/// "412 films · 38 reviews · 6 lists" (BG-PROF-01, M-PROFILE-02.cinema-profile-additions): a
/// count the visitor may not see is `null` and left out; `null` when none is known.
String? _counts(LobbyDto lobby) {
  final parts = [
    if (lobby.filmCount case final n?) countOf(n, 'film'),
    if (lobby.reviewCount case final n?) countOf(n, 'review'),
    if (lobby.listCount case final n?) countOf(n, 'list'),
  ];
  return parts.isEmpty ? null : parts.join(' · ');
}

/// A verified cinema's account type under its name, with the type's icon ("Film club").
class _AccountTypeBadge extends StatelessWidget {
  const _AccountTypeBadge({required this.id, required this.type});

  final String id;
  final AccountType type;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final icon = switch (type) {
      AccountType.filmClub => Symbols.groups_rounded,
      AccountType.independentCinema => Symbols.theaters_rounded,
      AccountType.festival => Symbols.festival_rounded,
      AccountType.critic => Symbols.rate_review_rounded,
    };
    final name = accountTypeName(type);
    return withTestId(
      id,
      Container(
        padding: const EdgeInsets.fromLTRB(8, 4, 10, 4),
        decoration: BoxDecoration(
          color: colors.verifiedContainer,
          borderRadius: BorderRadius.circular(SolarisRadius.s),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(icon, size: 16, color: colors.verifiedTick),
            const SizedBox(width: SolarisSpacing.s1 + 2),
            Text(
              name.toUpperCase(),
              semanticsLabel: name,
              style: context.type.monoS.copyWith(
                color: colors.textPrimary,
                letterSpacing: 0.9,
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// NOW SHOWING: the four favorite frames. The owner's empty frames are buttons that open the
/// picker; visitors see only the filled ones.
class _Favorites extends StatelessWidget {
  const _Favorites({
    required this.id,
    required this.films,
    required this.owner,
    required this.editing,
    required this.onEdit,
    required this.onSetUp,
  });

  final String id;
  final List<ProfileFilmCard> films;
  final bool owner;
  final bool editing;
  final VoidCallback onEdit;
  final VoidCallback onSetUp;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final empty = films.isEmpty;
    final label = editing ? 'TAP A FRAME' : 'FOUR FAVORITES';
    final slots = <Widget>[
      for (var i = 0; i < 4; i++)
        Expanded(
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s1),
            child: i < films.length
                ? _filled(context, i, films[i])
                : owner
                ? _EmptyFrame(
                    id: '$id.favorite-${i + 1}',
                    label: 'Add favorite ${i + 1}',
                    onTap: onEdit,
                  )
                : const SizedBox.shrink(),
          ),
        ),
    ];
    return withTestId(
      '$id.favorites',
      Container(
        margin: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
        padding: const EdgeInsets.all(SolarisSpacing.s3),
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(SolarisRadius.l - 2),
          gradient: LinearGradient(
            begin: Alignment.topCenter,
            end: Alignment.bottomCenter,
            colors: [colors.surface2, colors.surface1],
          ),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                Expanded(
                  child: Semantics(
                    header: true,
                    child: DisplayText(
                      'Now showing',
                      style: type.displayS.copyWith(fontSize: 20),
                    ),
                  ),
                ),
                if (owner)
                  withTestId(
                    '$id.edit-favorites',
                    Semantics(
                      button: true,
                      label: 'Edit favorites',
                      excludeSemantics: true,
                      onTap: onEdit,
                      child: InkWell(
                        onTap: onEdit,
                        borderRadius: BorderRadius.circular(SolarisRadius.s),
                        child: ConstrainedBox(
                          constraints: const BoxConstraints(
                            minHeight: SolarisSize.touchMin,
                          ),
                          child: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Text(
                                label,
                                style: type.monoS.copyWith(
                                  color: colors.textTertiary,
                                  letterSpacing: 0.9,
                                ),
                              ),
                              const SizedBox(width: SolarisSpacing.s1),
                              Icon(
                                Symbols.edit_rounded,
                                size: 14,
                                color: colors.textTertiary,
                              ),
                            ],
                          ),
                        ),
                      ),
                    ),
                  )
                else
                  Text(
                    'FAVORITES',
                    style: type.monoS.copyWith(
                      color: colors.textTertiary,
                      letterSpacing: 0.9,
                    ),
                  ),
              ],
            ),
            if (owner && empty) ...[
              const SizedBox(height: SolarisSpacing.s1),
              Text(
                'Your lobby is empty. Pick the four films that define you.',
                textAlign: TextAlign.center,
                style: type.bodyM.copyWith(color: colors.textSecondary),
              ),
            ],
            const SizedBox(height: SolarisSpacing.s2 + 2),
            Row(crossAxisAlignment: CrossAxisAlignment.start, children: slots),
            if (owner && empty && !editing) ...[
              const SizedBox(height: SolarisSpacing.s3),
              Button.primary(
                id: '$id.set-up',
                label: 'Set up my cinema',
                icon: Symbols.auto_awesome_rounded,
                expand: true,
                onPressed: onSetUp,
              ),
            ],
          ],
        ),
      ),
    );
  }

  Widget _filled(BuildContext context, int index, ProfileFilmCard film) {
    final poster = PosterCard(
      id: editing ? null : '$id.favorite-${index + 1}',
      filmId: film.id,
      title: film.title,
      year: film.releaseYear,
      posterUrl: tmdbImage(film.posterPath),
      size: PosterSize.grid,
    );
    if (!editing) return poster;
    // While editing, a filled frame opens the picker instead of the film.
    return withTestId(
      '$id.favorite-${index + 1}',
      Semantics(
        button: true,
        label: 'Change favorite ${index + 1}: ${film.title}',
        excludeSemantics: true,
        onTap: onEdit,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: onEdit,
          child: AbsorbPointer(child: poster),
        ),
      ),
    );
  }
}

/// An empty favorite frame: dashed, with a plus; a button for the owner.
class _EmptyFrame extends StatelessWidget {
  const _EmptyFrame({required this.id, required this.label, this.onTap});

  final String id;
  final String label;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      id,
      Semantics(
        button: onTap != null,
        label: label,
        excludeSemantics: true,
        onTap: onTap,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: onTap,
          child: AspectRatio(
            aspectRatio: SolarisSize.posterRatio,
            child: CustomPaint(
              painter: DashedFramePainter(color: colors.outlineStrong),
              child: Center(
                child: Icon(
                  Symbols.add_rounded,
                  size: 28,
                  color: colors.textTertiary,
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// A dashed rounded outline (empty favorite frames, hint cards).
class DashedFramePainter extends CustomPainter {
  const DashedFramePainter({
    required this.color,
    this.radius = SolarisRadius.poster,
  });

  final Color color;
  final double radius;

  @override
  void paint(Canvas canvas, Size size) {
    final path = Path()
      ..addRRect(
        RRect.fromRectAndRadius(
          (Offset.zero & size).deflate(1),
          Radius.circular(radius),
        ),
      );
    final paint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2;
    for (final metric in path.computeMetrics()) {
      for (var d = 0.0; d < metric.length; d += 10) {
        canvas.drawPath(metric.extractPath(d, d + 6), paint);
      }
    }
  }

  @override
  bool shouldRepaint(DashedFramePainter old) =>
      old.color != color || old.radius != radius;
}

class _HintCard extends StatelessWidget {
  const _HintCard({
    required this.icon,
    required this.title,
    required this.text,
  });

  final IconData icon;
  final String title;
  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return Padding(
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s5,
        SolarisSpacing.s4,
        0,
      ),
      child: CustomPaint(
        painter: DashedFramePainter(
          color: colors.outlineSubtle,
          radius: SolarisRadius.l - 2,
        ),
        child: Padding(
          padding: const EdgeInsets.all(SolarisSpacing.s4 - 2),
          child: Row(
            children: [
              Icon(icon, size: 24, color: colors.textTertiary),
              const SizedBox(width: SolarisSpacing.s3),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(title, style: type.labelL),
                    const SizedBox(height: 2),
                    Text(
                      text,
                      style: type.bodyM.copyWith(
                        fontSize: 13,
                        color: colors.textSecondary,
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _SectionFailed extends StatelessWidget {
  const _SectionFailed({required this.id, required this.onRetry});

  final String id;
  final Future<void> Function() onRetry;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(
      SolarisSpacing.s4,
      SolarisSpacing.s5,
      SolarisSpacing.s4,
      0,
    ),
    child: ErrorState(id: id, inline: true, onRetry: onRetry),
  );
}

/// A titled horizontal row of posters.
class _PosterShelf extends StatelessWidget {
  const _PosterShelf({
    required this.id,
    required this.title,
    required this.films,
    this.trailing,
    this.height = 156,
  });

  final String id;
  final String title;
  final List<Widget> films;
  final Widget? trailing;
  final double height;

  @override
  Widget build(BuildContext context) => withTestId(
    id,
    Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s4),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Gutter(
            child: SectionTitle(title: title, trailing: trailing),
          ),
          const SizedBox(height: SolarisSpacing.s1),
          SizedBox(
            height: height,
            child: ListView.separated(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s4,
              ),
              itemCount: films.length,
              separatorBuilder: (_, _) =>
                  const SizedBox(width: SolarisSpacing.s2),
              itemBuilder: (context, i) => SizedBox(width: 72, child: films[i]),
            ),
          ),
        ],
      ),
    ),
  );
}

/// WATCHED: each watched film once, by date watched, rating or release year, for a year or all.
class _WatchedShelf extends StatelessWidget {
  const _WatchedShelf({
    required this.id,
    required this.shelf,
    required this.hasMore,
    required this.loadingMore,
    required this.onMore,
    required this.owner,
    required this.sort,
    required this.year,
    required this.onSort,
    required this.onYear,
    required this.onRetry,
  });

  final String id;
  final Load<List<ShelfFilmDto>> shelf;
  final bool hasMore;
  final bool loadingMore;
  final VoidCallback onMore;
  final bool owner;
  final ShelfSort sort;
  final int? year;
  final VoidCallback onSort;
  final VoidCallback onYear;
  final Future<void> Function() onRetry;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final shelf = this.shelf;
    Widget body;
    switch (shelf) {
      case Ready(:final data) when data.isNotEmpty:
        body = SizedBox(
          height: 110,
          child: ListView.separated(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
            itemCount: data.length + (hasMore ? 1 : 0),
            separatorBuilder: (_, _) =>
                const SizedBox(width: SolarisSpacing.s2),
            itemBuilder: (context, i) {
              if (i == data.length) {
                return loadingMore
                    ? const Skeleton.poster()
                    : Center(
                        child: IconAction(
                          id: '$id.watched-more',
                          icon: Symbols.chevron_right_rounded,
                          label: 'Show more films',
                          onPressed: onMore,
                        ),
                      );
              }
              final item = data[i];
              return SizedBox(
                width: 72,
                child: PosterCard(
                  id: '$id.watched-${item.film.id}',
                  filmId: item.film.id,
                  title: item.film.title,
                  year: item.film.releaseYear,
                  posterUrl: tmdbImage(item.film.posterPath),
                  size: PosterSize.grid,
                  myRating: item.rating?.toDouble(),
                ),
              );
            },
          ),
        );
      case Ready():
        body = Gutter(
          child: Text(
            year != null
                ? 'No films watched in $year.'
                : owner
                ? 'Films you log show here, each once.'
                : 'Nothing watched yet.',
            style: type.bodyM.copyWith(color: colors.textSecondary),
          ),
        );
      case Failed():
        body = Gutter(
          child: ErrorState(
            id: '$id.watched-error',
            inline: true,
            onRetry: onRetry,
          ),
        );
      case Loading() || Hidden():
        body = SizedBox(
          height: 110,
          child: ListView(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
            children: [
              for (var i = 0; i < 4; i++) ...[
                const Skeleton.poster(),
                const SizedBox(width: SolarisSpacing.s2),
              ],
            ],
          ),
        );
    }
    return Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s5),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Gutter(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                SectionTitle(id: '$id.watched-shelf', title: 'Watched'),
                Wrap(
                  spacing: SolarisSpacing.s1 + 2,
                  runSpacing: SolarisSpacing.s1,
                  children: [
                    SolarisChip(
                      id: '$id.shelf-sort',
                      label: sort.label,
                      icon: Symbols.sort_rounded,
                      kind: ChipKind.dropdown,
                      onTap: onSort,
                    ),
                    SolarisChip(
                      id: '$id.shelf-year',
                      label: year == null ? 'All years' : '$year',
                      kind: ChipKind.dropdown,
                      onTap: onYear,
                    ),
                  ],
                ),
              ],
            ),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          body,
          // The shelf's ledge.
          Container(
            height: 6,
            margin: const EdgeInsets.only(top: 2),
            decoration: BoxDecoration(
              gradient: LinearGradient(
                begin: Alignment.topCenter,
                end: Alignment.bottomCenter,
                colors: [colors.surface3, colors.surface1],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _ListsSection extends StatelessWidget {
  const _ListsSection({
    required this.id,
    required this.page,
    required this.owner,
    required this.onNew,
    required this.onSeeAll,
  });

  final String id;
  final ListsPageDto page;
  final bool owner;
  final VoidCallback onNew;
  final VoidCallback onSeeAll;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final shown = page.lists.take(3).toList();
    final more = page.hasMore || page.lists.length > shown.length;
    return Padding(
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s5,
        SolarisSpacing.s4,
        0,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          SectionTitle(
            id: '$id.lists-section',
            title: 'Lists',
            trailing: owner
                ? Button.secondary(
                    id: '$id.new-list',
                    label: 'New list',
                    icon: Symbols.add_rounded,
                    onPressed: onNew,
                  )
                : null,
          ),
          const SizedBox(height: SolarisSpacing.s2),
          if (shown.isEmpty)
            CustomPaint(
              painter: DashedFramePainter(
                color: colors.outlineSubtle,
                radius: SolarisRadius.l - 2,
              ),
              child: Padding(
                padding: const EdgeInsets.all(SolarisSpacing.s4 - 2),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('No lists yet', style: type.labelL),
                    const SizedBox(height: 2),
                    Text(
                      'Group films your way: a marathon plan, a rainy-day stack, a '
                      'list for a friend.',
                      style: type.bodyM.copyWith(
                        fontSize: 13,
                        color: colors.textSecondary,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          for (final list in shown)
            ListRow(id: '$id.list-${list.id}', list: list),
          if (more)
            Align(
              alignment: Alignment.centerLeft,
              child: QuietLink(
                id: '$id.lists-see-all',
                label: 'See all lists',
                onTap: onSeeAll,
              ),
            ),
        ],
      ),
    );
  }
}
