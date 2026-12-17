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
import 'parts.dart';
import 'privacy_rules.dart';

const _id = ScreenIds.privacyPreview;

/// What M-PRIVACY-02 previews: the settings shown on Privacy and the first viewer. The route
/// opens only with one (`routes.dart`).
class PrivacyPreview {
  const PrivacyPreview({required this.settings, required this.viewer});

  final PrivacySettings settings;
  final Viewer viewer;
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
/// The cinema itself (M-PROFILE-02) is the profile area's screen and not built yet; until it is,
/// the preview shows the cinema's header and the visible sections by name.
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
      final answer = await AppScope.of(context).api.users
          .privacyPreview(viewer: _wire(viewer));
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

/// The cinema's header and the sections the viewer gets.
class _Cinema extends StatelessWidget {
  const _Cinema({required this.sections});

  final List<Section> sections;

  static IconData _icon(Section section) => switch (section) {
    Section.diary => Symbols.calendar_month_rounded,
    Section.reviews => Symbols.rate_review_rounded,
    Section.lists => Symbols.format_list_bulleted_rounded,
    Section.watchlist => Symbols.bookmark_rounded,
    Section.stats => Symbols.bar_chart_rounded,
  };

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final username = AppScope.of(context).session.me?.username;
    return ListView(
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s4,
        SolarisSpacing.s4,
        SolarisSpacing.s8,
      ),
      children: [
        if (username != null)
          Column(
            children: [
              Container(
                padding: const EdgeInsets.all(SolarisSpacing.s1),
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  border: Border.all(color: colors.accentText, width: 2),
                ),
                child: Avatar(name: username, size: SolarisSize.avatarL),
              ),
              const SizedBox(height: SolarisSpacing.s3),
              DisplayText(
                username,
                style: type.displayM,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                textAlign: TextAlign.center,
              ),
              Text(
                '@$username',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: type.bodyM.copyWith(color: colors.textSecondary),
              ),
            ],
          ),
        for (final section in sections)
          withTestId(
            '$_id.section.${section.key}',
            Container(
              margin: const EdgeInsets.only(top: SolarisSpacing.s4),
              padding: const EdgeInsets.all(SolarisSpacing.s4),
              decoration: BoxDecoration(
                color: colors.surface1,
                borderRadius: BorderRadius.circular(SolarisRadius.l),
              ),
              child: Row(
                children: [
                  Icon(_icon(section), color: colors.textSecondary),
                  const SizedBox(width: SolarisSpacing.s3),
                  Expanded(
                    child: DisplayText(section.label, style: type.displayS),
                  ),
                ],
              ),
            ),
          ),
      ],
    );
  }
}
