import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/users/models/privacy_change.dart';
import '../../api/generated/users/models/privacy_level.dart';
import '../../api/generated/users/models/privacy_settings.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../account/account_parts.dart';
import '../auth/auth_parts.dart' show Countdown, formatWait;
import '../catalog/parts.dart' show LoadFailed;
import 'privacy_preview_screen.dart';
import 'privacy_rules.dart';

const _id = ScreenIds.privacy;

/// M-PRIVACY-01 Privacy settings (FR-02.3, FR-02.4, FR-02.12): who sees the cinema and each
/// section, "Use my ratings for film twins", and the preview rows. Every change applies at once
/// and is saved on its own (`PATCH /api/users/me/privacy` with that field only). Changes are sent
/// one after another, so an earlier answer never undoes a later change.
class PrivacyScreen extends StatefulWidget {
  const PrivacyScreen({super.key});

  @override
  State<PrivacyScreen> createState() => _PrivacyScreenState();
}

class _PrivacyScreenState extends State<PrivacyScreen> {
  final _wait = Countdown();

  /// The settings as the API last answered them.
  PrivacySettings? _saved;

  /// Changes not answered yet, oldest first; the first one is on its way.
  final _pending = <PrivacyChange>[];

  /// What did not save, for "Try again".
  PrivacyChange? _failed;
  bool _sending = false;
  bool _loadFailed = false;
  bool _loaded = false;

  @override
  void initState() {
    super.initState();
    _wait.addListener(() => setState(() {}));
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_loaded) {
      _loaded = true;
      _load();
    }
  }

  @override
  void dispose() {
    _wait.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    setState(() => _loadFailed = false);
    try {
      final settings = await AppScope.of(context).api.users.privacy();
      if (mounted) setState(() => _saved = settings);
    } on DioException {
      if (mounted) setState(() => _loadFailed = true);
    }
  }

  /// What the screen shows: the saved settings with the pending changes applied.
  PrivacySettings? get _shown {
    final saved = _saved;
    if (saved == null) return null;
    return _pending.fold<PrivacySettings>(saved, applyChange);
  }

  void _change(PrivacyChange change) {
    setState(() {
      _failed = null;
      _pending.add(change);
    });
    _send();
  }

  /// Sends the queued changes one after another. It keeps going after the user leaves the
  /// screen, so every change made here is saved (SEC-MOB-07); a failure then shows as a toast.
  Future<void> _send() async {
    if (_sending) return;
    _sending = true;
    final users = AppScope.of(context).api.users;
    final messenger = ScaffoldMessenger.of(context);
    void toast(String text) => messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(SnackBar(content: Text(text)));
    while (_pending.isNotEmpty) {
      final change = _pending.first;
      try {
        final settings = await users.changePrivacy(body: change);
        _update(() {
          _saved = settings;
          _pending.removeAt(0);
        });
        if (_pending.isEmpty) toast('Privacy settings saved');
      } on DioException catch (error) {
        final failure = ApiError.from(error);
        // Every change not saved goes back; "Try again" sends them together.
        _update(() {
          _failed = _pending.reduce(mergeChanges);
          _pending.clear();
        });
        if (!mounted) {
          toast("Couldn't save. Your previous levels are kept.");
        } else if (failure.code == 'rate_limited') {
          _wait.start(failure.retryAfter ?? const Duration(seconds: 60));
        }
      }
    }
    _sending = false;
  }

  /// `setState` while the screen is shown; after it closed, only the state changes.
  void _update(VoidCallback change) => mounted ? setState(change) : change();

  void _retry() {
    final failed = _failed;
    if (failed != null) _change(failed);
  }

  void _preview(PrivacySettings settings, Viewer viewer) => context.push(
    Routes.privacyPreview,
    extra: PrivacyPreview(settings: settings, viewer: viewer),
  );

  @override
  Widget build(BuildContext context) {
    final shown = _shown;
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Privacy'),
          actions: [if (_pending.isNotEmpty) const _Saving()],
        ),
        body: shown != null
            ? _body(shown)
            : _loadFailed
            ? LoadFailed(screenId: _id, retry: _load)
            : const Center(child: CircularProgressIndicator()),
      ),
    );
  }

  Widget _body(PrivacySettings settings) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    final secondary = text.bodyMedium?.copyWith(color: palette.textSecondary);
    // While a 429 counts down nothing can be changed; the banner says until when.
    final locked = _wait.running;
    // Not lazy: the whole form is short, and every row stays reachable for tests and screen
    // readers.
    return SingleChildScrollView(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (_failed != null) _failedBanner(),
          Padding(
            padding: const EdgeInsets.fromLTRB(
              SolarisSpacing.s4,
              SolarisSpacing.s4,
              SolarisSpacing.s4,
              0,
            ),
            child: Text(
              'Choose who can see your cinema. Changes save automatically.',
              style: secondary,
            ),
          ),
          const SettingsSection('WHOLE PROFILE'),
          _LevelControl(
            id: '$_id.profile',
            label: 'Who can see my cinema',
            value: settings.profile,
            onChanged: locked
                ? null
                : (level) => _change(PrivacyChange(profile: level)),
          ),
          _Explain(
            icon: Icons.info_outline,
            text: profileExplain(settings.profile),
          ),
          const SettingsSection('SECTIONS'),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
            child: Text(
              'The stricter level wins. When your profile is more private than a section, the '
              'profile level applies. Diary covers entries, watched shelves and individual '
              'ratings.',
              style: secondary,
            ),
          ),
          if (settings.useRatingsForTwins)
            const _Explain(
              icon: Icons.star_outline,
              text:
                  'Your ratings still help us find your film twins, but nobody else can see '
                  'them.',
            ),
          for (final section in Section.values) ...[
            _LevelControl(
              id: '$_id.${section.key}',
              label: section.label,
              value: section.levelOf(settings),
              // Options more open than the profile would change nothing: greyed.
              floor: settings.profile,
              onChanged: locked
                  ? null
                  : (level) => _change(section.change(level)),
            ),
            _Explain(
              id: '$_id.${section.key}.explain',
              icon: isLimited(settings.profile, section.levelOf(settings))
                  ? Icons.lock_outline
                  : Icons.visibility_outlined,
              warn: isLimited(settings.profile, section.levelOf(settings)),
              text: sectionExplain(settings.profile, section.levelOf(settings)),
            ),
          ],
          const SettingsSection('FILM TWINS'),
          TestId(
            '$_id.use-ratings-for-twins',
            child: SwitchListTile(
              value: settings.useRatingsForTwins,
              onChanged: locked
                  ? null
                  : (on) => _change(PrivacyChange(useRatingsForTwins: on)),
              title: const Text('Use my ratings for film twins'),
              subtitle: Text(
                settings.useRatingsForTwins
                    ? 'Your ratings help find your film twins. Nobody else can see them.'
                    : "You won't appear in other people's film twins, match suggestions or "
                          'shared favorites. You still see your own film twins.',
              ),
            ),
          ),
          const SettingsSection('PREVIEW MY CINEMA AS'),
          for (final (viewer, icon, sub) in const [
            (Viewer.visitor, Icons.travel_explore, 'Not logged in'),
            (Viewer.loggedIn, Icons.person_outline, 'Anyone with an account'),
            (Viewer.match, Icons.join_inner, 'A mutual film twin'),
          ])
            SettingsRow(
              id: '$_id.preview-${viewer.key}',
              icon: icon,
              label: viewer == Viewer.loggedIn
                  ? 'Logged-in user'
                  : viewer.label,
              value: sub,
              trailing: chevron,
              onTap: () => _preview(settings, viewer),
            ),
        ],
      ),
    );
  }

  /// M-PRIVACY-01.save-failed: the change went back; "Try again" resends it.
  Widget _failedBanner() {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    final waiting = _wait.running;
    return TestId(
      '$_id.save-failed',
      child: Container(
        margin: const EdgeInsets.fromLTRB(
          SolarisSpacing.s4,
          SolarisSpacing.s4,
          SolarisSpacing.s4,
          0,
        ),
        padding: const EdgeInsets.all(SolarisSpacing.s3),
        decoration: BoxDecoration(
          color: palette.dangerContainer,
          borderRadius: BorderRadius.circular(SolarisRadius.m),
        ),
        child: Row(
          children: [
            Icon(Icons.cloud_off, color: palette.dangerText),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Text(
                "Couldn't save. Your previous levels are kept.",
                style: text.bodyMedium?.copyWith(color: palette.dangerText),
              ),
            ),
            TestId(
              '$_id.save-failed.try-again',
              child: TextButton(
                onPressed: waiting ? null : _retry,
                child: Text(
                  waiting
                      ? 'Try again in ${formatWait(_wait.remaining)}'
                      : 'Try again',
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// "SAVING" in the app bar while a change is on its way (M-PRIVACY-01.saving).
class _Saving extends StatelessWidget {
  const _Saving();

  @override
  Widget build(BuildContext context) => TestId(
    '$_id.saving',
    child: Padding(
      padding: const EdgeInsets.only(right: SolarisSpacing.s4),
      child: Row(
        children: [
          const SizedBox.square(
            dimension: SolarisSpacing.s3,
            child: CircularProgressIndicator(strokeWidth: 2),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          Text(
            'SAVING',
            style: Theme.of(context).textTheme.labelSmall
                ?.copyWith(color: context.palette.textSecondary),
          ),
        ],
      ),
    ),
  );
}

/// A three-way level choice ("Diary visibility, Public, 1 of 3, selected"). Options more open
/// than [floor] are disabled; without [onChanged] the whole control is.
class _LevelControl extends StatelessWidget {
  const _LevelControl({
    required this.id,
    required this.label,
    required this.value,
    required this.onChanged,
    this.floor,
  });

  final String id;
  final String label;
  final PrivacyLevel value;
  final PrivacyLevel? floor;
  final ValueChanged<PrivacyLevel>? onChanged;

  static String _key(PrivacyLevel level) => switch (level) {
    PrivacyLevel.public => 'public',
    PrivacyLevel.matchesOnly => 'matches-only',
    PrivacyLevel.private => 'private',
  };

  static IconData _icon(PrivacyLevel level) => switch (level) {
    PrivacyLevel.public => Icons.public,
    PrivacyLevel.matchesOnly => Icons.join_inner,
    PrivacyLevel.private => Icons.lock_outline,
  };

  @override
  Widget build(BuildContext context) {
    final floor = this.floor;
    final onChanged = this.onChanged;
    return TestId(
      id,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(
          SolarisSpacing.s4,
          SolarisSpacing.s3,
          SolarisSpacing.s4,
          0,
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(label, style: Theme.of(context).textTheme.titleSmall),
            const SizedBox(height: SolarisSpacing.s2),
            Semantics(
              label: '$label visibility',
              child: SegmentedButton<PrivacyLevel>(
                segments: [
                  for (final level in PrivacyLevel.values)
                    ButtonSegment(
                      value: level,
                      icon: Icon(_icon(level)),
                      enabled: floor == null || level.index >= floor.index,
                      label: TestId(
                        '$id.${_key(level)}',
                        child: Text(
                          levelLabel(level),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                    ),
                ],
                selected: {value},
                showSelectedIcon: true,
                onSelectionChanged: onChanged == null
                    ? null
                    : (selection) {
                        if (selection.single != value) {
                          onChanged(selection.single);
                        }
                      },
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// A one-line explanation under a control.
class _Explain extends StatelessWidget {
  const _Explain({
    required this.icon,
    required this.text,
    this.id,
    this.warn = false,
  });

  final String? id;
  final IconData icon;
  final String text;
  final bool warn;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final color = warn ? palette.warningText : palette.textSecondary;
    final row = Padding(
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s2,
        SolarisSpacing.s4,
        SolarisSpacing.s2,
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(icon, size: SolarisSpacing.s4, color: color),
          const SizedBox(width: SolarisSpacing.s2),
          Expanded(
            child: Text(
              text,
              style: Theme.of(context).textTheme.bodySmall
                  ?.copyWith(color: color),
            ),
          ),
        ],
      ),
    );
    final id = this.id;
    return id == null ? row : TestId(id, child: row);
  }
}
