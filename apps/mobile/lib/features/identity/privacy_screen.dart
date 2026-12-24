import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' hide PrivacyPreview;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';
import 'privacy_preview_screen.dart';
import 'privacy_rules.dart';

const _id = ScreenIds.privacy;

/// M-PRIVACY-01 Privacy settings (FR-02.3, FR-02.4, FR-02.12; design question 25): who sees the
/// cinema (WHOLE PROFILE) and each section (SECTIONS), "Use my ratings for film twins", and the
/// PREVIEW MY CINEMA AS rows. Every change applies at once and is saved on its own
/// (`PATCH /api/users/me/privacy` with that field only). Changes are sent one after another, so
/// an earlier answer never undoes a later change, and keep saving after the user leaves (a
/// failure then shows as a toast). A failed change returns its control to the saved level and
/// "Try again" resends it; while a `429` counts down nothing can be changed.
class PrivacyScreen extends StatefulWidget {
  const PrivacyScreen({super.key});

  @override
  State<PrivacyScreen> createState() => _PrivacyScreenState();
}

class _PrivacyScreenState extends State<PrivacyScreen> {
  final _wait = WaitCountdown();

  /// The settings as the API last answered them.
  PrivacySettings? _saved;

  /// Changes not answered yet, oldest first; the first one is on its way.
  final _pending = <PrivacyChange>[];

  /// What did not save, for "Try again".
  PrivacyChange? _failed;
  bool _sending = false;

  /// Done when every change made so far is saved or refused; the preview waits for it.
  Future<void> _settled = Future.value();
  bool _loadFailed = false;
  bool _loaded = false;

  @override
  void initState() {
    super.initState();
    _wait.addListener(_tick);
  }

  void _tick() {
    if (mounted) setState(() {});
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_loaded) {
      _loaded = true;
      unawaited(_load());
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
    if (!_sending) _settled = _send();
  }

  /// Sends the queued changes one after another. It keeps going after the user leaves the
  /// screen, so every change made here is saved (SEC-MOB-08); a failure then shows as a toast.
  /// The changes belong to the session they were made in: when it ends or another account signs
  /// in, the changes not sent yet are dropped, never sent for the next one (SR-64).
  Future<void> _send() async {
    if (_sending) return;
    _sending = true;
    final scope = AppScope.of(context);
    final users = scope.api.users;
    final session = scope.session;
    final epoch = session.epoch;
    // The root navigator's context outlives this screen, for the toasts after it closed.
    final toastContext = Navigator.of(context, rootNavigator: true).context;
    void toast(String text, ToastKind kind) {
      // Nothing about the last account's changes is shown to the next one.
      if (session.epoch != epoch) return;
      showToast(
        mounted ? context : toastContext,
        text,
        kind: kind,
        id: kind == ToastKind.success ? '$_id.saved' : null,
      );
    }

    while (_pending.isNotEmpty) {
      if (session.epoch != epoch) {
        _update(_pending.clear);
        break;
      }
      final change = _pending.first;
      try {
        final settings = await users.changePrivacy(body: change);
        _update(() {
          _saved = settings;
          _pending.removeAt(0);
        });
        if (_pending.isEmpty) {
          toast('Privacy settings saved', ToastKind.success);
        }
      } on DioException catch (error) {
        final failure = ApiError.from(error);
        // Every change not saved goes back; "Try again" sends them together.
        _update(() {
          _failed = _pending.reduce(mergeChanges);
          _pending.clear();
        });
        if (!mounted) {
          toast(
            "Couldn't save. Your previous levels are kept.",
            ToastKind.error,
          );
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

  void _preview(PrivacySettings settings, Viewer viewer) => unawaited(
    context.push(
      Paths.privacyPreview,
      extra: PrivacyPreview(
        settings: settings,
        viewer: viewer,
        settled: _settled,
      ),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final shown = _shown;
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: 'Privacy',
        leading: AppBarLeading.back,
        onBack: () => leaveTo(context, Paths.settings),
        trailing: _pending.isNotEmpty ? const _Saving() : null,
      ),
      scrollable: false,
      body: shown != null
          ? _page(shown)
          : _loadFailed
          ? ErrorState(id: '$_id.load-failed', onRetry: _load)
          : const Center(child: CircularProgressIndicator()),
    );
  }

  /// The failure notice stays above the scrolling form, so it is seen wherever the change was
  /// made (M-PRIVACY-01.save-failed).
  Widget _page(PrivacySettings settings) => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: [
      if (_failed != null)
        Padding(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            SolarisSpacing.s2,
            SolarisSpacing.s4,
            0,
          ),
          child: _failedNotice(),
        ),
      Expanded(
        child: SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            SolarisSpacing.s2,
            SolarisSpacing.s4,
            SolarisSpacing.s6,
          ),
          child: _body(settings),
        ),
      ),
    ],
  );

  Widget _body(PrivacySettings settings) {
    final colors = context.colors;
    final type = context.type;
    final secondary = type.bodyM.copyWith(color: colors.textSecondary);
    // While a 429 counts down nothing can be changed; the notice says until when.
    final locked = _wait.running;
    // Not lazy: the whole form is short, and every row stays reachable for tests and screen
    // readers.
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          'Choose who can see your cinema. Changes save automatically.',
          style: secondary,
        ),
        const SizedBox(height: SolarisSpacing.s4),
        _Card(
          children: [
            Eyebrow('WHOLE PROFILE'),
            const SizedBox(height: SolarisSpacing.s1),
            Text('Who can see my cinema', style: type.titleL),
            const SizedBox(height: SolarisSpacing.s3),
            _LevelControl(
              id: '$_id.profile',
              label: 'Who can see my cinema',
              icons: true,
              value: settings.profile,
              onChanged: locked
                  ? null
                  : (level) => _change(PrivacyChange(profile: level)),
            ),
            _Explain(
              icon: Symbols.info_rounded,
              text: profileExplain(settings.profile),
            ),
          ],
        ),
        const SectionLabel('SECTIONS'),
        Text(
          'The stricter level wins. When your profile is more private than a section, the '
          'profile level applies. Diary covers entries, watched shelves and individual '
          'ratings.',
          style: secondary,
        ),
        // UI-187: who sees my ratings, truthfully, from the Diary's level.
        _Explain(
          id: '$_id.ratings.explain',
          icon: Symbols.star_rounded,
          text: ratingsExplain(settings.profile, settings.diary),
        ),
        for (final section in Section.values) ...[
          const SizedBox(height: SolarisSpacing.s4),
          _Card(
            children: [
              Text(section.label, style: type.titleL),
              const SizedBox(height: SolarisSpacing.s3),
              _LevelControl(
                id: '$_id.${section.key}',
                label: section.label,
                value: section.levelOf(settings),
                // Every level stays open: a section can be set before the profile opens up.
                onChanged: locked
                    ? null
                    : (level) => _change(section.change(level)),
              ),
              _Explain(
                id: '$_id.${section.key}.explain',
                icon: isLimited(settings.profile, section.levelOf(settings))
                    ? Symbols.lock_rounded
                    : Symbols.visibility_rounded,
                warn: isLimited(settings.profile, section.levelOf(settings)),
                text: sectionExplain(
                  settings.profile,
                  section.levelOf(settings),
                ),
              ),
            ],
          ),
        ],
        const SectionLabel('FILM TWINS'),
        SettingsGroup(
          children: [
            withTestId(
              '$_id.use-ratings-for-twins',
              SwitchListTile(
                value: settings.useRatingsForTwins,
                onChanged: locked
                    ? null
                    : (on) => _change(PrivacyChange(useRatingsForTwins: on)),
                activeThumbColor: colors.accentOnFill,
                activeTrackColor: colors.accentFill,
                contentPadding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s4,
                  vertical: SolarisSpacing.s1,
                ),
                title: Text(
                  'Use my ratings for film twins',
                  style: type.titleM,
                ),
                subtitle: Text(
                  settings.useRatingsForTwins
                      ? 'Your ratings help find your film twins. Who can see them follows '
                            'your Diary.'
                      : "You won't appear in other people's film twins, match suggestions or "
                            'shared favorites. You still see your own film twins.',
                  style: secondary,
                ),
              ),
            ),
          ],
        ),
        const SectionLabel('PREVIEW MY CINEMA AS'),
        SettingsGroup(
          children: [
            for (final (viewer, icon, sub) in const [
              (Viewer.visitor, Symbols.travel_explore_rounded, 'Not logged in'),
              (
                Viewer.loggedIn,
                Symbols.person_rounded,
                'Anyone with an account',
              ),
              (Viewer.match, Symbols.join_inner_rounded, 'A mutual film twin'),
            ])
              SettingsRow(
                id: '$_id.preview-${viewer.key}',
                icon: icon,
                label: viewer == Viewer.loggedIn
                    ? 'Logged-in user'
                    : viewer.label,
                value: sub,
                trailing: const Chevron(),
                onTap: () => _preview(settings, viewer),
              ),
          ],
        ),
      ],
    );
  }

  /// M-PRIVACY-01.save-failed: the change went back; "Try again" resends it.
  Widget _failedNotice() {
    final waiting = _wait.running;
    return SolarisBanner.inline(
      id: '$_id.save-failed',
      tone: BannerTone.danger,
      icon: Symbols.cloud_off_rounded,
      title: "Couldn't save. Your previous levels are kept.",
      action: NoticeAction(
        id: '$_id.save-failed.try-again',
        label: waiting
            ? 'Try again in ${formatWait(_wait.remaining)}'
            : 'Try again',
        onPressed: waiting ? null : _retry,
      ),
    );
  }
}

/// "SAVING" in the app bar while a change is on its way (M-PRIVACY-01.saving).
class _Saving extends StatelessWidget {
  const _Saving();

  @override
  Widget build(BuildContext context) => withTestId(
    '$_id.saving',
    Padding(
      padding: const EdgeInsets.only(right: SolarisSpacing.s3),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          SizedBox.square(
            dimension: SolarisSpacing.s3,
            child: CircularProgressIndicator(
              strokeWidth: 2,
              color: context.colors.textSecondary,
            ),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          Text(
            'SAVING',
            style: context.type.monoS.copyWith(
              color: context.colors.textSecondary,
            ),
          ),
        ],
      ),
    ),
  );
}

/// A card on `surface.1` around one level choice.
class _Card extends StatelessWidget {
  const _Card({required this.children});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) => Container(
    padding: const EdgeInsets.fromLTRB(
      SolarisSpacing.s4,
      SolarisSpacing.s4,
      SolarisSpacing.s4,
      SolarisSpacing.s3,
    ),
    decoration: BoxDecoration(
      color: context.colors.surface1,
      borderRadius: BorderRadius.circular(SolarisRadius.l),
    ),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: children,
    ),
  );
}

/// A three-way level choice (C-SEGMENTED, "Diary, Public, 1 of 3, selected"). Every option is
/// open; without [onChanged] the whole control is disabled.
class _LevelControl extends StatelessWidget {
  const _LevelControl({
    required this.id,
    required this.label,
    required this.value,
    required this.onChanged,
    this.icons = false,
  });

  final String id;
  final String label;
  final PrivacyLevel value;
  final ValueChanged<PrivacyLevel>? onChanged;

  /// The big choices of the whole profile, with an icon above each label.
  final bool icons;

  static String _key(PrivacyLevel level) => switch (level) {
    PrivacyLevel.public => 'public',
    PrivacyLevel.matchesOnly => 'matches-only',
    PrivacyLevel.private => 'private',
  };

  static IconData _icon(PrivacyLevel level) => switch (level) {
    PrivacyLevel.public => Symbols.public_rounded,
    PrivacyLevel.matchesOnly => Symbols.join_inner_rounded,
    PrivacyLevel.private => Symbols.lock_rounded,
  };

  @override
  Widget build(BuildContext context) {
    final onChanged = this.onChanged;
    return Segmented<PrivacyLevel>(
      id: id,
      label: '$label visibility',
      value: value,
      options: [
        for (final level in PrivacyLevel.values)
          SegmentedOption(
            value: level,
            label: levelLabel(level),
            icon: icons ? _icon(level) : null,
            id: _key(level),
          ),
      ],
      onChanged: onChanged == null
          ? null
          : (level) {
              if (level != value) onChanged(level);
            },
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
    final colors = context.colors;
    final color = warn ? colors.warningText : colors.textSecondary;
    return withTestId(
      id,
      Padding(
        padding: const EdgeInsets.only(top: SolarisSpacing.s3),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Padding(
              padding: const EdgeInsets.only(top: 1),
              child: Icon(icon, size: 16, color: color),
            ),
            const SizedBox(width: SolarisSpacing.s2),
            Expanded(
              child: Text(
                text,
                style: context.type.bodyM.copyWith(color: color),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
