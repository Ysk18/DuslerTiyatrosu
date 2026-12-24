import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../api/generated/users/models/privacy_preview.dart' as server;
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import '../profile/parts.dart' show ProfilePhoto;
import 'parts.dart';
import 'privacy_rules.dart';

const _id = ScreenIds.privacyPreview;

/// What M-PRIVACY-02 previews: the settings shown on Privacy and the first viewer. The route
/// opens only with one (`routes.dart`).
class PrivacyPreview {
  const PrivacyPreview({
    required this.settings,
    required this.viewer,
    this.settled,
  });

  final PrivacySettings settings;
  final Viewer viewer;

  /// The changes still on their way when the preview opened. The server is asked after them:
  /// before, it would answer with the old levels.
  final Future<void>? settled;
}

/// M-PRIVACY-02 Profile preview (FR-02.4): my cinema as a visitor, a logged-in user or a match
/// sees it. The "PREVIEW AS" banner has Exit, the viewer choice and the sentence that explains
/// what is missing. Hidden sections are simply not there (no lock, no placeholder); a hidden
/// profile previews as the one "not found" screen (C-NOT-FOUND).
///
/// Which parts the viewer sees is the server's answer for each viewer (BG-ID-06, UI-015:
/// `GET /api/users/me/privacy/preview`, the same rule as every visit); until it has answered, or
/// when it cannot, the levels on Privacy work it out ([visibleSections]). The sentence explains
/// the levels.
///
/// Below the banner is my cinema with what the viewer gets of it: photo, name, bio, favorites, and
/// each open section with its films and lists ([_Cinema]).
class PrivacyPreviewScreen extends StatefulWidget {
  const PrivacyPreviewScreen({super.key, required this.preview});

  final PrivacyPreview preview;

  @override
  State<PrivacyPreviewScreen> createState() => _PrivacyPreviewScreenState();
}

class _PrivacyPreviewScreenState extends State<PrivacyPreviewScreen> {
  late Viewer _viewer = widget.preview.viewer;
  bool _asked = false;

  /// The server's answer per viewer, once it came.
  final Map<Viewer, server.PrivacyPreview> _answers = {};
  final Set<Viewer> _asking = {};

  static PrivacyPreviewViewer _wire(Viewer viewer) => switch (viewer) {
    Viewer.visitor => PrivacyPreviewViewer.visitor,
    Viewer.loggedIn => PrivacyPreviewViewer.loggedIn,
    Viewer.match => PrivacyPreviewViewer.match,
  };

  Future<void> _ask(Viewer viewer) async {
    if (_answers.containsKey(viewer) || !_asking.add(viewer)) return;
    try {
      final users = AppScope.of(context).api.users;
      await widget.preview.settled;
      if (!mounted) return;
      final answer = await users.privacyPreview(viewer: _wire(viewer));
      if (mounted) setState(() => _answers[viewer] = answer);
    } on Object {
      // The levels answer instead.
    } finally {
      _asking.remove(viewer);
    }
  }

  static bool _sees(server.PrivacyPreview answer, Section section) =>
      switch (section) {
        Section.diary => answer.diary,
        Section.reviews => answer.reviews,
        Section.lists => answer.lists,
        Section.watchlist => answer.watchlist,
        Section.stats => answer.stats,
      };

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    // The cinema's header needs the account; read it when this app run has not.
    if (!_asked) {
      _asked = true;
      if (AppScope.of(context).session.me == null) unawaited(loadMe(context));
      unawaited(_ask(_viewer));
    }
  }

  @override
  Widget build(BuildContext context) {
    final settings = widget.preview.settings;
    final answer = _answers[_viewer];
    final visible = answer == null
        ? visibleSections(settings, _viewer)
        : answer.profile
        ? [
            for (final section in Section.values)
              if (_sees(answer, section)) section,
          ]
        : const <Section>[];
    final hidden = answer == null
        ? !canSee(_viewer, settings.profile)
        : !answer.profile;
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: 'My cinema',
        leading: AppBarLeading.back,
      ),
      scrollable: false,
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _banner(settings),
          Expanded(
            child: hidden
                ? NotFound(id: '$_id.not-found')
                : ListenableBuilder(
                    listenable: AppScope.of(context).session,
                    builder: (context, _) => _Cinema(sections: visible),
                  ),
          ),
        ],
      ),
    );
  }

  Widget _banner(PrivacySettings settings) {
    final colors = context.colors;
    final type = context.type;
    return Container(
      margin: const EdgeInsets.fromLTRB(
        SolarisSpacing.s2,
        SolarisSpacing.s1,
        SolarisSpacing.s2,
        SolarisSpacing.s2,
      ),
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s1,
        SolarisSpacing.s1,
        SolarisSpacing.s3,
      ),
      decoration: BoxDecoration(
        color: colors.accentContainer,
        borderRadius: BorderRadius.circular(SolarisRadius.l),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Icon(
                Symbols.visibility_rounded,
                size: 20,
                color: colors.accentText,
              ),
              const SizedBox(width: SolarisSpacing.s2),
              Expanded(
                child: Semantics(
                  liveRegion: true,
                  child: Text(
                    'PREVIEW AS: ${_viewer.banner}',
                    style: type.monoS.copyWith(color: colors.textPrimary),
                  ),
                ),
              ),
              withTestId(
                '$_id.exit',
                TextButton(
                  onPressed: () => context.pop(),
                  style: TextButton.styleFrom(
                    foregroundColor: colors.accentText,
                    textStyle: type.labelL,
                  ),
                  child: const Text('Exit'),
                ),
              ),
            ],
          ),
          Padding(
            padding: const EdgeInsets.only(right: SolarisSpacing.s3),
            child: Segmented<Viewer>(
              id: '$_id.viewer',
              label: 'Preview as',
              value: _viewer,
              options: [
                for (final viewer in Viewer.values)
                  SegmentedOption(
                    value: viewer,
                    label: viewer.label,
                    id: viewer.key,
                  ),
              ],
              onChanged: (viewer) {
                setState(() => _viewer = viewer);
                unawaited(_ask(viewer));
              },
            ),
          ),
          const SizedBox(height: SolarisSpacing.s3),
          Padding(
            padding: const EdgeInsets.only(right: SolarisSpacing.s3),
            child: withTestId(
              '$_id.sentence',
              Text(
                previewSentence(settings, _viewer),
                style: type.bodyM.copyWith(color: colors.textSecondary),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// My cinema as the viewer gets it. The parts are read as mine and only the open [sections] are
/// shown; a part that cannot be read keeps its name alone.
class _Cinema extends StatefulWidget {
  const _Cinema({required this.sections});

  final List<Section> sections;

  @override
  State<_Cinema> createState() => _CinemaState();
}

class _CinemaState extends State<_Cinema> {
  String? _username;
  LobbyDto? _lobby;
  ShelvesPageDto? _watched;
  WatchlistPageDto? _watchlist;
  ListsPageDto? _lists;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _start();
  }

  @override
  void didUpdateWidget(_Cinema old) {
    super.didUpdateWidget(old);
    _start(); // The account may have come meanwhile.
  }

  void _start() {
    final scope = AppScope.of(context);
    final username = scope.session.me?.username;
    if (username == null || username == _username) return;
    _username = username;
    final profile = scope.api.profile;
    unawaited(_read(profile.lobby(username: username), (v) => _lobby = v));
    unawaited(
      _read(
        profile.shelves(username: username, sort: 'watched'),
        (v) => _watched = v,
      ),
    );
    unawaited(
      _read(profile.watchlist(username: username), (v) => _watchlist = v),
    );
    unawaited(_read(profile.lists(username: username), (v) => _lists = v));
  }

  Future<void> _read<T>(Future<T> request, void Function(T value) keep) async {
    try {
      final value = await request;
      if (mounted) setState(() => keep(value));
    } on Object {
      // The part keeps its name alone.
    }
  }

  static IconData _icon(Section section) => switch (section) {
    Section.diary => Symbols.calendar_month_rounded,
    Section.reviews => Symbols.rate_review_rounded,
    Section.lists => Symbols.format_list_bulleted_rounded,
    Section.watchlist => Symbols.bookmark_rounded,
    Section.stats => Symbols.bar_chart_rounded,
  };

  @override
  Widget build(BuildContext context) {
    final username = AppScope.of(context).session.me?.username;
    final lobby = _lobby;
    return ListView(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s4),
      children: [
        if (username != null) _gutter(_header(username, lobby)),
        if (lobby != null && lobby.favorites.isNotEmpty)
          Padding(
            padding: const EdgeInsets.only(top: SolarisSpacing.s6),
            child: Shelf(
              id: '$_id.favorites',
              title: 'Now showing',
              children: _posters(lobby.favorites),
            ),
          ),
        for (final section in widget.sections)
          withTestId(
            '$_id.section.${section.key}',
            Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s4),
              child: _section(section),
            ),
          ),
      ],
    );
  }

  Widget _gutter(Widget child) => Padding(
    padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
    child: child,
  );

  Widget _header(String username, LobbyDto? lobby) {
    final colors = context.colors;
    final type = context.type;
    final name = lobby?.displayName ?? username;
    final bio = lobby?.bio;
    return Column(
      children: [
        ProfilePhoto(
          username: username,
          name: name,
          version: lobby?.photoVersion,
          ring: colors.accentText,
        ),
        const SizedBox(height: SolarisSpacing.s3),
        DisplayText(
          name,
          style: type.displayM,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          textAlign: TextAlign.center,
        ),
        Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Flexible(
              child: Text(
                '@$username',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: type.bodyM.copyWith(color: colors.textSecondary),
              ),
            ),
            if (lobby?.verified ?? false) ...[
              const SizedBox(width: SolarisSpacing.s1),
              const BlueTick(size: 16),
            ],
          ],
        ),
        if (bio != null) ...[
          const SizedBox(height: SolarisSpacing.s3),
          Text(bio, textAlign: TextAlign.center, style: type.bodyM),
        ],
      ],
    );
  }

  static List<Widget> _posters(List<ProfileFilmCard> films) => [
    for (final film in films.take(12))
      PosterCard(
        filmId: film.id,
        title: film.title,
        posterUrl: tmdbImage(film.posterPath),
        caption: true,
      ),
  ];

  Widget _section(Section section) {
    final watched = _watched?.films ?? const [];
    final saved = _watchlist?.films ?? const [];
    final lists = _lists?.lists ?? const [];
    return switch (section) {
      Section.diary when watched.isNotEmpty => Shelf(
        title: 'Watched',
        children: _posters([for (final film in watched) film.film]),
      ),
      Section.watchlist when saved.isNotEmpty => Shelf(
        title: section.label,
        children: _posters(saved),
      ),
      Section.lists when lists.isNotEmpty => _gutter(
        _card(
          section,
          below: [
            for (final list in lists.take(3))
              Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s3),
                child: Row(
                  children: [
                    Expanded(
                      child: Text(
                        list.title,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: context.type.titleM,
                      ),
                    ),
                    Text(
                      _films(list.filmCount),
                      style: context.type.bodyM.copyWith(
                        color: context.colors.textSecondary,
                      ),
                    ),
                  ],
                ),
              ),
          ],
        ),
      ),
      _ => _gutter(_card(section)),
    };
  }

  static String _films(int n) => n == 1 ? '1 film' : '$n films';

  /// How much is in a section, once the lobby has said so.
  String? _amount(Section section) => switch (section) {
    Section.diary => switch (_lobby?.filmCount) {
      final n? => _films(n),
      null => null,
    },
    Section.reviews => switch (_lobby?.reviewCount) {
      final n? => n == 1 ? '1 review' : '$n reviews',
      null => null,
    },
    Section.lists => switch (_lobby?.listCount) {
      final n? => n == 1 ? '1 list' : '$n lists',
      null => null,
    },
    _ => null,
  };

  Widget _card(Section section, {List<Widget> below = const []}) {
    final colors = context.colors;
    final type = context.type;
    return Container(
      padding: const EdgeInsets.all(SolarisSpacing.s4),
      decoration: BoxDecoration(
        color: colors.surface1,
        borderRadius: BorderRadius.circular(SolarisRadius.l),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Icon(_icon(section), color: colors.textSecondary),
              const SizedBox(width: SolarisSpacing.s3),
              Expanded(child: DisplayText(section.label, style: type.displayS)),
              if (_amount(section) case final amount?)
                Text(
                  amount,
                  style: type.bodyM.copyWith(color: colors.textSecondary),
                ),
            ],
          ),
          ...below,
        ],
      ),
    );
  }
}
