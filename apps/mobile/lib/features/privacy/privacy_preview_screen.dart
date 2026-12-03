import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/users/models/privacy_settings.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'privacy_rules.dart';

const _id = ScreenIds.privacyPreview;

/// What M-PRIVACY-02 previews: the settings shown on Privacy and the first viewer.
class PrivacyPreview {
  const PrivacyPreview({required this.settings, required this.viewer});

  final PrivacySettings settings;
  final Viewer viewer;
}

/// M-PRIVACY-02 Profile preview (FR-02.4): my cinema as a visitor, a logged-in user or a match
/// sees it. Hidden sections are simply not there; a hidden profile previews as the one "not
/// found" screen. The sections are named only: the cinema itself (M-PROFILE-02) is profile's
/// screen and takes over this body when it lands.
class PrivacyPreviewScreen extends StatefulWidget {
  const PrivacyPreviewScreen({super.key, required this.preview});

  final PrivacyPreview preview;

  @override
  State<PrivacyPreviewScreen> createState() => _PrivacyPreviewScreenState();
}

class _PrivacyPreviewScreenState extends State<PrivacyPreviewScreen> {
  late Viewer _viewer = widget.preview.viewer;

  @override
  Widget build(BuildContext context) {
    final settings = widget.preview.settings;
    final visible = visibleSections(settings, _viewer);
    final hidden = !canSee(_viewer, settings.profile);
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(title: const Text('My cinema')),
        body: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            _banner(settings),
            Expanded(
              child: hidden ? const _NotFound() : _Cinema(sections: visible),
            ),
          ],
        ),
      ),
    );
  }

  Widget _banner(PrivacySettings settings) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    return Container(
      color: palette.accentContainer,
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s2,
        SolarisSpacing.s2,
        SolarisSpacing.s3,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Icon(Icons.visibility_outlined, color: palette.textPrimary),
              const SizedBox(width: SolarisSpacing.s2),
              Expanded(
                child: Text(
                  'PREVIEW AS: ${_viewer.banner}',
                  style: text.labelMedium,
                ),
              ),
              TestId(
                '$_id.exit',
                child: TextButton(
                  onPressed: () => context.pop(),
                  child: const Text('Exit'),
                ),
              ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Padding(
            padding: const EdgeInsets.only(right: SolarisSpacing.s2),
            child: SegmentedButton<Viewer>(
              segments: [
                for (final viewer in Viewer.values)
                  ButtonSegment(
                    value: viewer,
                    label: TestId(
                      '$_id.viewer.${viewer.key}',
                      child: Text(viewer.label),
                    ),
                  ),
              ],
              selected: {_viewer},
              onSelectionChanged: (selection) =>
                  setState(() => _viewer = selection.single),
            ),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          TestId(
            '$_id.sentence',
            child: Text(
              previewSentence(settings, _viewer),
              style: text.bodyMedium?.copyWith(color: palette.textSecondary),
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

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    final username = AppScope.of(context).session.me?.username;
    return ListView(
      padding: const EdgeInsets.all(SolarisSpacing.s4),
      children: [
        if (username != null)
          Row(
            children: [
              CircleAvatar(
                radius: SolarisSize.avatarL / 2,
                backgroundColor: palette.surface3,
                child: Text(
                  username
                      .substring(0, username.length < 2 ? 1 : 2)
                      .toUpperCase(),
                  style: text.titleLarge,
                ),
              ),
              const SizedBox(width: SolarisSpacing.s4),
              Expanded(child: Text('@$username', style: text.titleMedium)),
            ],
          ),
        for (final section in sections)
          TestId(
            '$_id.section.${section.key}',
            child: Card(
              margin: const EdgeInsets.only(top: SolarisSpacing.s4),
              child: ListTile(title: Text(section.label)),
            ),
          ),
      ],
    );
  }
}

/// M-PRIVACY-02.preview-as-visitor-profile-private: the same "not found" everyone gets.
class _NotFound extends StatelessWidget {
  const _NotFound();

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return TestId(
      '$_id.not-found',
      child: Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s6),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              'Nothing here',
              style: text.titleLarge,
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              "This page doesn't exist, or it's no longer available.",
              style: text.bodyMedium?.copyWith(
                color: context.palette.textSecondary,
              ),
              textAlign: TextAlign.center,
            ),
          ],
        ),
      ),
    );
  }
}
