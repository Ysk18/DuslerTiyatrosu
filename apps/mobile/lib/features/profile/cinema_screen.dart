import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/profile/models/lobby_dto.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../diary/year_in_film_card.dart';
import '../safety/report_sheet.dart';
import '../safety/safety_menu.dart';
import '../system/not_found_screen.dart';
import 'about_editor.dart';
import 'cinema_tabs.dart';
import 'favorites_screen.dart';
import 'photo_editor.dart';
import 'profile_parts.dart';
import 'profile_photo.dart';
import 'share_link.dart';

/// The username of the signed-in user, or `null` when it can't be read (the cinema then
/// shows as it does to any visitor).
Future<String?> signedInUsername(BuildContext context) =>
    AppScope.of(context).api.auth
        .me()
        .then<String?>((me) => me.username)
        .catchError((Object _) => null);

/// Someone's cinema at `/u/:username` (M-PROFILE-01 visited, M-PROFILE-02 when it is the
/// signed-in user's own).
class CinemaScreen extends StatefulWidget {
  const CinemaScreen({super.key, required this.username});

  final String username;

  @override
  State<CinemaScreen> createState() => _CinemaScreenState();
}

class _CinemaScreenState extends State<CinemaScreen> {
  Future<String?>? _viewer;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _viewer ??= signedInUsername(context);
  }

  @override
  Widget build(BuildContext context) =>
      CinemaView(username: widget.username, viewer: _viewer!);
}

enum _Status { loading, hidden, failed, ready }

/// A cinema (FR-07.1, FR-07.6, FR-07.8, FR-07.9): the lobby with the photo and the four
/// favorite frames, then the Watched shelf, Diary, Watchlist and Lists as tabs. Every section
/// answers `404` when it is private, so each tab says so on its own; a hidden lobby is the
/// not-found screen (FR-02.5).
class CinemaView extends StatefulWidget {
  const CinemaView({
    super.key,
    required this.username,
    required this.viewer,
    this.actions = const [],
  });

  final String username;

  /// The signed-in user's username; the cinema is theirs when it matches.
  final Future<String?> viewer;

  /// App bar actions (the bell on the Profile tab).
  final List<Widget> actions;

  @override
  State<CinemaView> createState() => _CinemaViewState();
}

class _CinemaViewState extends State<CinemaView> {
  static const _tabs = [
    ('watched', 'Watched'),
    ('diary', 'Diary'),
    ('watchlist', 'Watchlist'),
    ('lists', 'Lists'),
  ];

  static const _favoriteFrames = 4;

  var _status = _Status.loading;
  LobbyDto? _lobby;
  var _own = false;

  /// Who is looking; `null` when unknown, and then no ⋯ is offered (never on my own cinema).
  String? _viewerName;
  var _tab = 0;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_lobby == null && _status == _Status.loading) _load();
  }

  Future<void> _load() async {
    // A reload after a change keeps the lobby on screen until the answer arrives.
    if (_lobby == null) setState(() => _status = _Status.loading);
    final api = AppScope.of(context).api.profile;
    try {
      final lobby = await api.lobby(username: widget.username);
      final viewer = await widget.viewer;
      if (!mounted) return;
      setState(() {
        _lobby = lobby;
        _viewerName = viewer;
        _own =
            viewer != null &&
            viewer.toLowerCase() == lobby.username.toLowerCase();
        _status = _Status.ready;
      });
    } catch (error) {
      if (!mounted) return;
      setState(
        () => _status = isNotFound(error) ? _Status.hidden : _Status.failed,
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final lobby = _lobby;
    if (_status == _Status.hidden) return const NotFoundScreen();
    final id = _own ? ScreenIds.myCinema : ScreenIds.visitedCinema;
    return TestId(
      id,
      child: Scaffold(
        appBar: AppBar(
          title: Text(_own ? 'My cinema' : 'Cinema'),
          actions: [
            ...widget.actions,
            if (lobby != null && _viewerName != null && !_own)
              _menu(context, id, lobby),
          ],
        ),
        body: switch (_status) {
          _Status.ready when lobby != null => _cinema(context, id, lobby),
          _Status.failed => FailedLoad(id: '$id.try-again', retry: _load),
          _ => const LoadingLine(),
        },
      ),
    );
  }

  /// The ⋯ of someone else's cinema (M-PROFILE-01.denizs-cinema-menu, FR-02.11): Share cinema,
  /// Report @{username}, Block @{username}. After a block the cinema closes.
  Widget _menu(BuildContext context, String id, LobbyDto lobby) {
    final menuId = '$id.more';
    return SafetyMenuButton(
      id: menuId,
      target: ReportTarget.user(id: lobby.id, username: lobby.username),
      items: [
        shareItem(
          context,
          menuId: menuId,
          label: 'Share cinema',
          link: webLink(Routes.cinema(lobby.username)),
        ),
      ],
      onBlocked: _leave,
    );
  }

  /// Leaves the cinema of someone just blocked: back where the visit came from, else Home.
  void _leave() {
    if (!mounted) return;
    if (context.canPop()) {
      context.pop();
    } else {
      context.go(Routes.home);
    }
  }

  Widget _cinema(BuildContext context, String id, LobbyDto lobby) {
    final username = lobby.username;
    final title = _title(context, id, lobby);
    return ListView(
      padding: const EdgeInsets.all(SolarisSpacing.s4),
      children: [
        if (_own)
          PhotoEditor(
            id: id,
            username: username,
            version: lobby.photoVersion,
            title: title,
            onChanged: _load,
          )
        else
          Row(
            children: [
              ProfilePhoto(
                id: '$id.photo',
                username: username,
                version: lobby.photoVersion,
              ),
              const SizedBox(width: SolarisSpacing.s4),
              Expanded(child: title),
            ],
          ),
        ..._bio(context, id, lobby),
        const SizedBox(height: SolarisSpacing.s6),
        Wrap(
          spacing: SolarisSpacing.s3,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            Semantics(
              header: true,
              child: Text(
                'NOW SHOWING · FAVORITES',
                style: SolarisText.monoS.copyWith(
                  color: context.palette.textSecondary,
                ),
              ),
            ),
            if (_own)
              TestId(
                '$id.edit-favorites',
                child: TextButton(
                  onPressed: () => _editFavorites(lobby),
                  child: const Text('Edit favorites'),
                ),
              ),
          ],
        ),
        const SizedBox(height: SolarisSpacing.s3),
        _favorites(context, id, lobby),
        if (_own) ...[
          const SizedBox(height: SolarisSpacing.s6),
          YearInFilmCard(id: '$id.year-in-film'),
        ],
        const SizedBox(height: SolarisSpacing.s6),
        _tabBar(id),
        const SizedBox(height: SolarisSpacing.s4),
        _panel(id, username),
      ],
    );
  }

  /// The display name (the username when none is set), then the @username (FR-07.3).
  Widget _title(BuildContext context, String id, LobbyDto lobby) {
    final text = Theme.of(context).textTheme;
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Flexible(
              child: Semantics(
                header: true,
                child: TestId(
                  '$id.name',
                  child: Text(
                    lobby.displayName ?? lobby.username,
                    style: text.headlineSmall,
                  ),
                ),
              ),
            ),
            if (_own)
              TestId(
                '$id.edit-about',
                child: IconButton(
                  tooltip: 'Edit name and bio',
                  onPressed: () => _editAbout(lobby),
                  icon: const Icon(Icons.edit_outlined),
                ),
              ),
          ],
        ),
        Row(
          children: [
            Flexible(
              child: TestId(
                '$id.username',
                child: Text(
                  '@${lobby.username}',
                  style: text.bodyMedium?.copyWith(
                    color: context.palette.textSecondary,
                  ),
                ),
              ),
            ),
            // The blue tick right after the @username (FR-03.4).
            if (lobby.verified) ...[
              const SizedBox(width: SolarisSpacing.s1),
              TestId(
                '$id.verified',
                child: Icon(
                  Icons.verified,
                  size: 18,
                  color: context.palette.verifiedTick,
                  semanticLabel: 'Verified account',
                ),
              ),
            ],
          ],
        ),
      ],
    );
  }

  /// The bio under the photo; the owner without one is invited to write it.
  List<Widget> _bio(BuildContext context, String id, LobbyDto lobby) {
    final bio = lobby.bio;
    if (bio == null && !_own) return const [];
    return [
      const SizedBox(height: SolarisSpacing.s3),
      TestId(
        '$id.bio',
        child: Text(
          bio ?? 'Add a line about your taste',
          style: Theme.of(context).textTheme.bodyMedium?.copyWith(
            color: bio == null ? context.palette.textTertiary : null,
          ),
        ),
      ),
    ];
  }

  Future<void> _editAbout(LobbyDto lobby) async {
    final saved = await editAbout(
      context,
      name: lobby.displayName ?? lobby.username,
      bio: lobby.bio,
    );
    if (!saved || !mounted) return;
    showToast(context, 'Name and bio saved');
    await _load();
  }

  Future<void> _editFavorites(LobbyDto lobby) async {
    if (!await editFavorites(context, lobby.favorites) || !mounted) return;
    showToast(context, 'Your lobby is saved');
    await _load();
  }

  Widget _tabBar(String id) => DefaultTabController(
    length: _tabs.length,
    initialIndex: _tab,
    child: TabBar(
      isScrollable: true,
      tabAlignment: TabAlignment.start,
      onTap: (index) => setState(() => _tab = index),
      tabs: [
        for (final (key, label) in _tabs)
          TestId('$id.tab-$key', child: Tab(text: label)),
      ],
    ),
  );

  Widget _panel(String id, String username) {
    final key = ValueKey('$username-${_tabs[_tab].$1}');
    return switch (_tab) {
      1 => DiaryTab(key: key, screen: id, username: username),
      2 => WatchlistTab(key: key, screen: id, username: username, own: _own),
      3 => ListsTab(key: key, screen: id, username: username, own: _own),
      _ => ShelvesTab(key: key, screen: id, username: username),
    };
  }

  Widget _favorites(BuildContext context, String id, LobbyDto lobby) =>
      LayoutBuilder(
        builder: (context, constraints) {
          const gap = SolarisSpacing.s2;
          final width =
              (constraints.maxWidth - gap * (_favoriteFrames - 1)) /
              _favoriteFrames;
          return Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              for (var n = 0; n < _favoriteFrames; n++) ...[
                if (n > 0) const SizedBox(width: gap),
                SizedBox(
                  width: width,
                  child: TestId(
                    '$id.favorite-${n + 1}',
                    child: n < lobby.favorites.length
                        ? FilmLink(
                            film: lobby.favorites[n],
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                ProfilePoster(
                                  film: lobby.favorites[n],
                                  width: width,
                                ),
                                FilmCaption(film: lobby.favorites[n]),
                              ],
                            ),
                          )
                        : _EmptyFrame(width: width),
                  ),
                ),
              ],
            ],
          );
        },
      );
}

class _EmptyFrame extends StatelessWidget {
  const _EmptyFrame({required this.width});

  final double width;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Container(
      width: width,
      height: width / SolarisSize.posterRatio,
      alignment: Alignment.center,
      padding: const EdgeInsets.all(SolarisSpacing.s1),
      decoration: BoxDecoration(
        border: Border.all(color: palette.outlineSubtle),
        borderRadius: BorderRadius.circular(SolarisRadius.poster),
      ),
      child: Text(
        'Empty frame',
        textAlign: TextAlign.center,
        overflow: TextOverflow.fade,
        style: Theme.of(context).textTheme.labelSmall
            ?.copyWith(color: palette.textTertiary),
      ),
    );
  }
}
