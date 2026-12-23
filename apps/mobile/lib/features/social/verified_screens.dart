import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';

/// Which verified page a route shows.
enum VerifiedPage {
  /// `/settings/verified`: the intro without an application, otherwise its status.
  entry,

  /// `/settings/verified/apply`: the form; pending or approved shows the status instead.
  apply,

  /// `/settings/verified/status`.
  status,
}

/// The verified account pages (FR-03.1, FR-03.2, FR-03.5): M-VERIFIED-02 intro, M-VERIFIED-03
/// form, M-VERIFIED-04 status. Reads the user's latest application first.
class VerifiedScreen extends StatefulWidget {
  const VerifiedScreen({super.key, required this.page});

  final VerifiedPage page;

  @override
  State<VerifiedScreen> createState() => _VerifiedScreenState();
}

class _VerifiedScreenState extends State<VerifiedScreen> {
  api.MyVerification? _mine;
  Object? _error;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      unawaited(_load());
    }
  }

  Future<void> _load() async {
    setState(() {
      _error = null;
      _mine = null;
    });
    try {
      final mine = await AppScope.of(context).api.verification.myStatus();
      if (mounted) setState(() => _mine = mine);
    } on Object catch (error) {
      if (mounted) setState(() => _error = error);
    }
  }

  @override
  Widget build(BuildContext context) {
    final error = _error;
    final mine = _mine;
    if (error != null || mine == null) {
      // Until the application is known, the page has the id of the route's screen.
      return SolarisScaffold(
        id: switch (widget.page) {
          VerifiedPage.entry => ScreenIds.verifiedIntro,
          VerifiedPage.apply => ScreenIds.verifiedForm,
          VerifiedPage.status => ScreenIds.verifiedStatus,
        },
        appBar: const SolarisAppBar(title: 'Verified account'),
        body: error == null
            ? const Column(
                children: [
                  Skeleton.row(),
                  SizedBox(height: SolarisSpacing.s3),
                  Skeleton.row(),
                ],
              )
            : ErrorState(
                text: failureText(
                  error,
                  "Couldn't load your verified account. Check your connection and try again.",
                ),
                onRetry: () => unawaited(_load()),
              ),
      );
    }
    final application = mine.application;
    final settled =
        application != null &&
        (application.status == api.VerificationStatus.pending ||
            application.status == api.VerificationStatus.approved);
    return switch (widget.page) {
      VerifiedPage.entry when application == null => const _Intro(),
      VerifiedPage.apply when !settled => _Form(previous: application),
      _ when application == null => const _Intro(),
      _ => _Status(application: application),
    };
  }
}

/// Opens the form above the current page. When the form closes this page reloads, so after a
/// sent application it shows the status and Back from it returns to where the user came from
/// (#453). It reloads on every return: the form may have sent while another screen was on top,
/// and then closes without a result.
Future<void> _openForm(BuildContext context) async {
  final page = context.findAncestorStateOfType<_VerifiedScreenState>();
  await context.push<bool>(Paths.verifiedApply);
  if (page?.mounted ?? false) unawaited(page!._load());
}

class _Section extends StatelessWidget {
  const _Section(this.title);

  final String title;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(
      top: SolarisSpacing.s6,
      bottom: SolarisSpacing.s3,
    ),
    child: Semantics(
      header: true,
      child: Text(
        title.toUpperCase(),
        style: context.type.monoS.copyWith(color: context.colors.textTertiary),
      ),
    ),
  );
}

/// M-VERIFIED-02 · what the blue tick is, who it is for, what it does and does not, Apply.
class _Intro extends StatelessWidget {
  const _Intro();

  static const id = ScreenIds.verifiedIntro;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    Widget line(IconData icon, String text, Color color) => Padding(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s3),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(icon, size: 20, color: color),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(child: Text(text, style: context.type.bodyL)),
        ],
      ),
    );
    return SolarisScaffold(
      id: id,
      appBar: const SolarisAppBar(),
      bottomAction: Button(
        id: '$id.apply',
        label: 'Apply',
        expand: true,
        onPressed: () => unawaited(_openForm(context)),
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const _PressPass(),
          const SizedBox(height: SolarisSpacing.s6),
          DisplayText('The blue tick', style: context.type.displayL),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            'It shows people that a film club, cinema, festival or critic on Solaris is the real one.',
            style: context.type.bodyL.copyWith(color: colors.textSecondary),
          ),
          const _Section("Who it's for"),
          for (final type in accountTypes)
            Padding(
              padding: const EdgeInsets.only(bottom: SolarisSpacing.s4),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Container(
                    width: 40,
                    height: 40,
                    decoration: BoxDecoration(
                      color: colors.verifiedContainer,
                      borderRadius: BorderRadius.circular(SolarisRadius.s),
                    ),
                    child: Icon(
                      type.icon,
                      size: 22,
                      color: colors.verifiedText,
                    ),
                  ),
                  const SizedBox(width: SolarisSpacing.s4),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(type.label, style: context.type.titleM),
                        Text(
                          type.description,
                          style: context.type.bodyM.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          const _Section('What it unlocks'),
          line(
            Symbols.check_rounded,
            'Create public rooms that anyone can find and join',
            colors.successText,
          ),
          line(
            Symbols.check_rounded,
            'A blue tick next to your name, everywhere',
            colors.successText,
          ),
          line(
            Symbols.check_rounded,
            'Your account type on your cinema, like "Film club"',
            colors.successText,
          ),
          const _Section("What it doesn't do"),
          line(
            Symbols.remove_rounded,
            "It doesn't change matching, privacy or recommendations",
            colors.textTertiary,
          ),
          line(
            Symbols.remove_rounded,
            "It isn't for personal or fan accounts",
            colors.textTertiary,
          ),
        ],
      ),
    );
  }
}

/// The intro's "Solaris · Press pass" card: the tick, VERIFIED and the four kinds.
class _PressPass extends StatelessWidget {
  const _PressPass();

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return ExcludeSemantics(
      child: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 280),
          child: ClipRRect(
            borderRadius: BorderRadius.circular(SolarisRadius.l),
            child: DecoratedBox(
              decoration: BoxDecoration(
                color: colors.surface2,
                border: Border.all(color: colors.outlineSubtle),
                borderRadius: BorderRadius.circular(SolarisRadius.l),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Container(
                    color: colors.accentFill,
                    padding: const EdgeInsets.symmetric(
                      vertical: SolarisSpacing.s3,
                    ),
                    alignment: Alignment.center,
                    child: Text(
                      'SOLARIS · PRESS PASS',
                      style: context.type.monoS.copyWith(
                        color: colors.accentOnFill,
                      ),
                    ),
                  ),
                  Padding(
                    padding: const EdgeInsets.all(SolarisSpacing.s4),
                    child: Column(
                      children: [
                        const BlueTick(size: 56),
                        const SizedBox(height: SolarisSpacing.s3),
                        DisplayText('Verified', style: context.type.displayL),
                        const SizedBox(height: SolarisSpacing.s2),
                        Text(
                          'CLUB · CINEMA · FESTIVAL · CRITIC',
                          textAlign: TextAlign.center,
                          style: context.type.monoS.copyWith(
                            color: colors.verifiedText,
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// M-VERIFIED-03 · the application: the account type (four cards), the description and a
/// supporting link. After a rejection or a removed tick, that status sits above the form and
/// the last answers are filled in. A failed send keeps the answers.
class _Form extends StatefulWidget {
  const _Form({required this.previous});

  final api.MyApplication? previous;

  @override
  State<_Form> createState() => _FormState();
}

class _FormState extends State<_Form> {
  /// Sent (or already pending): back to the page below, which reloads and shows the status. A
  /// form with nothing below it is replaced by the status page (#453). When another screen was
  /// opened on top meanwhile (a notification banner), popping would close that screen instead,
  /// so the form's own page reloads and shows the status in place.
  void _sent() {
    if (!(ModalRoute.of(context)?.isCurrent ?? true)) {
      final page = context.findAncestorStateOfType<_VerifiedScreenState>();
      if (page != null) unawaited(page._load());
      return;
    }
    context.canPop()
        ? context.pop(true)
        : context.pushReplacement(Paths.verifiedStatus);
  }

  static const id = ScreenIds.verifiedForm;

  late api.AccountType? _type = widget.previous?.accountType;
  late final _description = TextEditingController(
    text: widget.previous?.description ?? '',
  );
  late final _link = TextEditingController(text: widget.previous?.link ?? '');
  String? _typeError;
  String? _descriptionError;
  String? _linkError;
  String? _failed;
  bool _sending = false;

  bool get _dirty =>
      _type != widget.previous?.accountType ||
      _description.text != (widget.previous?.description ?? '') ||
      _link.text != (widget.previous?.link ?? '');

  /// Cancel asks before typed answers go, as Back does ([DiscardGuard]).
  Future<void> _cancel() async {
    if (context.canPop()) {
      await Navigator.of(context).maybePop();
      return;
    }
    if (_dirty && !await confirmDiscard(context, id: '$id.discard')) return;
    if (mounted) context.go(Paths.verified);
  }

  @override
  void dispose() {
    _description.dispose();
    _link.dispose();
    super.dispose();
  }

  Future<void> _send() async {
    final link = normalisedLink(_link.text);
    setState(() {
      _failed = null;
      _typeError = _type == null ? 'Choose the kind of account.' : null;
      _descriptionError = _description.text.trim().isEmpty
          ? 'Tell us a little about the account. This field is required.'
          : descriptionTooShort(_description.text)
          ? 'Tell us a little about the account, in at least $descriptionMin characters.'
          : descriptionTooLong(_description.text)
          ? 'The description must be $descriptionMin–$descriptionLimit characters.'
          : null;
      _linkError = link == null
          ? 'Enter a full web address, like https://example.com'
          : link.startsWith('http://')
          ? 'Use a secure https:// link'
          : null;
    });
    final type = _type;
    if (type == null ||
        link == null ||
        _descriptionError != null ||
        _linkError != null) {
      return;
    }
    setState(() => _sending = true);
    try {
      await AppScope.of(context).api.verification.apply(
        body: api.ApplicationForm(
          accountType: type,
          description: _description.text.trim(),
          link: link,
        ),
      );
      if (mounted) _sent();
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() => _sending = false);
      if (failure.status == 409) {
        _sent();
      } else if (failure.status == 422) {
        setState(() {
          if (RegExp(
            'link|url|https',
            caseSensitive: false,
          ).hasMatch(failure.message)) {
            _linkError = failure.message;
          } else {
            _descriptionError = failure.message;
          }
        });
      } else if (failure.status == 429) {
        setState(
          () => _failed =
              "You've sent a lot of applications today. Try again later.",
        );
      } else {
        setState(() => _failed = 'network');
      }
    } on Object {
      if (mounted) {
        setState(() {
          _sending = false;
          _failed = 'network';
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final previous = widget.previous;
    final link = normalisedLink(_link.text);
    return DiscardGuard(
      id: id,
      dirty: _dirty,
      fallback: Paths.verified,
      child: SolarisScaffold(
        id: id,
        appBar: const SolarisAppBar(),
        bottomAction: Row(
          children: [
            Expanded(
              child: Button.secondary(
                id: '$id.cancel',
                label: 'Cancel',
                expand: true,
                onPressed: () => unawaited(_cancel()),
              ),
            ),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Button(
                id: '$id.send',
                label: 'Send application',
                loading: _sending,
                loadingLabel: 'Sending',
                expand: true,
                onPressed: () => unawaited(_send()),
              ),
            ),
          ],
        ),
        body: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (previous != null &&
                (previous.status == api.VerificationStatus.rejected ||
                    previous.status == api.VerificationStatus.revoked)) ...[
              StatusCard(application: previous, compact: true),
              const SizedBox(height: SolarisSpacing.s5),
            ],
            Text(
              'VERIFIED ACCOUNT',
              style: context.type.monoS.copyWith(color: colors.accentText),
            ),
            DisplayText(
              'Apply for the blue tick',
              style: context.type.displayL,
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Text('Account type', style: context.type.labelL),
            const SizedBox(height: SolarisSpacing.s2),
            Semantics(
              container: true,
              label: 'Account type',
              child: GridView.count(
                crossAxisCount: 2,
                shrinkWrap: true,
                physics: const NeverScrollableScrollPhysics(),
                mainAxisSpacing: SolarisSpacing.s2,
                crossAxisSpacing: SolarisSpacing.s2,
                mainAxisExtent: 64,
                children: [
                  for (final type in accountTypes)
                    _TypeCard(
                      id: '$id.type.${type.testId}',
                      info: type,
                      selected: _type == type.type,
                      onTap: () => setState(() {
                        _type = type.type;
                        _typeError = null;
                      }),
                    ),
                ],
              ),
            ),
            if (_typeError != null)
              Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                child: Text(
                  _typeError!,
                  style: context.type.bodyM.copyWith(color: colors.dangerText),
                ),
              ),
            const SizedBox(height: SolarisSpacing.s5),
            SolarisTextField(
              id: '$id.description',
              label: 'Description',
              kind: TextFieldKind.multiline,
              controller: _description,
              hint: 'What the account does, where, and since when.',
              minLines: 4,
              maxLines: 8,
              maxLength: descriptionLimit,
              alwaysShowCounter: true,
              errorText: _descriptionError,
              helperText: descriptionTooShort(_description.text)
                  ? 'At least $descriptionMin characters.'
                  : null,
              // Every change: the minimum's hint follows the text, and an error goes once edited.
              onChanged: (_) => setState(() => _descriptionError = null),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            SolarisTextField(
              id: '$id.link',
              label: 'Supporting link',
              controller: _link,
              hint: 'https://',
              keyboardType: TextInputType.url,
              errorText: _linkError,
              helperText: link != null && link.startsWith('https://')
                  ? 'Looks good'
                  : 'A website or page that shows the account is yours.',
              onChanged: (_) => setState(() => _linkError = null),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Text(
              'The Solaris team reviews each application by hand and may open your link.',
              style: context.type.bodyM.copyWith(color: colors.textTertiary),
            ),
            if (_failed != null) ...[
              const SizedBox(height: SolarisSpacing.s4),
              TestId(
                '$id.error',
                child: Semantics(
                  liveRegion: true,
                  child: Container(
                    padding: const EdgeInsets.all(SolarisSpacing.s4),
                    decoration: BoxDecoration(
                      color: colors.dangerContainer,
                      borderRadius: BorderRadius.circular(SolarisRadius.m),
                    ),
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Icon(Symbols.error_rounded, color: colors.dangerText),
                        const SizedBox(width: SolarisSpacing.s3),
                        Expanded(
                          child: _failed == 'network'
                              ? Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    Text(
                                      "Couldn't send your application",
                                      style: context.type.titleM.copyWith(
                                        color: colors.dangerText,
                                      ),
                                    ),
                                    Text(
                                      'Your answers are kept. Check your connection and try again.',
                                      style: context.type.bodyM,
                                    ),
                                  ],
                                )
                              : Text(_failed!, style: context.type.bodyM),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

class _TypeCard extends StatelessWidget {
  const _TypeCard({
    required this.id,
    required this.info,
    required this.selected,
    required this.onTap,
  });

  final String id;
  final AccountTypeInfo info;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return TestId(
      id,
      child: Semantics(
        inMutuallyExclusiveGroup: true,
        checked: selected,
        button: true,
        label: '${info.label}. ${info.description}',
        excludeSemantics: true,
        child: Material(
          color: selected ? colors.accentContainer : colors.surface1,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            side: BorderSide(
              color: selected ? colors.accentText : colors.outlineSubtle,
              width: selected ? 2 : 1,
            ),
          ),
          child: InkWell(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            onTap: onTap,
            child: Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s3,
              ),
              child: Row(
                children: [
                  Icon(
                    info.icon,
                    size: 22,
                    color: selected ? colors.accentText : colors.verifiedText,
                  ),
                  const SizedBox(width: SolarisSpacing.s3),
                  Expanded(
                    child: Text(
                      info.label,
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: context.type.labelL,
                    ),
                  ),
                  if (selected)
                    Icon(
                      Symbols.check_circle_rounded,
                      size: 18,
                      color: colors.accentText,
                    ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// The application's state as a tinted card: the mark, the state, the title, what was sent
/// (pending) or why (not approved, removed), and what it means.
class StatusCard extends StatelessWidget {
  const StatusCard({
    super.key,
    required this.application,
    this.compact = false,
  });

  final api.MyApplication application;

  /// Above the form: no test ids (the status screen's own are not there).
  final bool compact;

  static const id = ScreenIds.verifiedStatus;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final (label, icon, title, text, tone, mark) = switch (application.status) {
      api.VerificationStatus.pending => (
        'PENDING',
        Symbols.schedule_rounded,
        'Application sent',
        "We'll let you know when it's reviewed. Solaris works as usual in the meantime.",
        colors.warningContainer,
        colors.warningText,
      ),
      api.VerificationStatus.approved => (
        'VERIFIED',
        Symbols.verified_rounded,
        "You're verified",
        'Your blue tick now shows next to your name everywhere on Solaris, and you can create public rooms.',
        colors.verifiedContainer,
        colors.verifiedTick,
      ),
      api.VerificationStatus.rejected => (
        'NOT APPROVED',
        Symbols.cancel_rounded,
        'Not approved this time',
        "Thanks for applying. The team couldn't confirm the account from what was sent.",
        colors.surface1,
        colors.dangerText,
      ),
      api.VerificationStatus.revoked => (
        'TICK REMOVED',
        Symbols.remove_moderator_rounded,
        'Your blue tick was removed',
        "Your account isn't verified any more, so you can't create new public rooms. Private rooms work as before.",
        colors.surface1,
        colors.textSecondary,
      ),
    };
    final reason =
        (application.status == api.VerificationStatus.rejected
            ? application.rejectionReason
            : application.revocationReason) ??
        'No reason was given.';
    final decided = application.revokedAt ?? application.decidedAt;
    final rows = <(String, String, String?)>[
      if (application.status == api.VerificationStatus.pending) ...[
        ('TYPE', accountTypeLabel(application.accountType), null),
        ('DESCRIPTION', application.description, null),
        ('LINK', shownLink(application.link), null),
        ('SENT', shortDate(application.createdAt), null),
      ] else if (application.status == api.VerificationStatus.approved)
        ('TYPE', accountTypeLabel(application.accountType), null)
      else
        ('REASON', reason, compact ? null : '$id.reason'),
    ];
    return Container(
      padding: const EdgeInsets.all(SolarisSpacing.s4),
      decoration: BoxDecoration(
        color: tone,
        border: Border.all(color: colors.outlineSubtle),
        borderRadius: BorderRadius.circular(SolarisRadius.l),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Container(
                width: 48,
                height: 48,
                decoration: BoxDecoration(
                  color: colors.surface0,
                  shape: BoxShape.circle,
                ),
                child: Icon(icon, fill: 1, color: mark),
              ),
              const SizedBox(width: SolarisSpacing.s3),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      compact && decided != null
                          ? '$label · ${shortDate(decided).toUpperCase()}'
                          : label,
                      style: context.type.monoS.copyWith(color: mark),
                    ),
                    DisplayText(title, style: context.type.displayM),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s3),
          for (final (name, value, testId) in rows)
            Padding(
              padding: const EdgeInsets.only(bottom: SolarisSpacing.s2),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    name,
                    style: context.type.monoS.copyWith(
                      color: colors.textTertiary,
                    ),
                  ),
                  withTestId(testId, Text(value, style: context.type.bodyL)),
                ],
              ),
            ),
          Text(
            text,
            style: context.type.bodyM.copyWith(color: colors.textSecondary),
          ),
        ],
      ),
    );
  }
}

/// M-VERIFIED-04 · pending, approved, not approved or tick removed: the mark, a status chip,
/// the title and what it means, then what was sent (pending, as a ticket stub "In review") or
/// the team's note (not approved, removed).
class _Status extends StatelessWidget {
  const _Status({required this.application});

  final api.MyApplication application;

  static const id = ScreenIds.verifiedStatus;

  @override
  Widget build(BuildContext context) {
    final status = application.status;
    final state = switch (status) {
      api.VerificationStatus.pending => 'pending',
      api.VerificationStatus.approved => 'approved',
      api.VerificationStatus.rejected => 'not-approved',
      api.VerificationStatus.revoked => 'tick-removed',
    };
    final again =
        status == api.VerificationStatus.rejected ||
        status == api.VerificationStatus.revoked;
    void back() =>
        context.canPop() ? context.pop() : context.go(Paths.settings);
    return SolarisScaffold(
      id: id,
      appBar: const SolarisAppBar(title: 'Verified account'),
      bottomAction: switch (status) {
        api.VerificationStatus.approved => Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Button(
              id: '$id.create-room',
              label: 'Create a public room',
              icon: Symbols.public_rounded,
              expand: true,
              onPressed: () => context.push(Paths.createRoom),
            ),
            TextButton(
              onPressed: back,
              style: TextButton.styleFrom(
                foregroundColor: context.colors.accentText,
                textStyle: context.type.labelL,
                minimumSize: const Size.fromHeight(SolarisSize.touchMin),
              ),
              child: const Text('Back to settings'),
            ),
          ],
        ),
        _ when again => Button(
          id: '$id.apply-again',
          label: 'Apply again',
          expand: true,
          onPressed: () => unawaited(_openForm(context)),
        ),
        _ => Button.secondary(
          id: '$id.back',
          label: 'Back to settings',
          expand: true,
          onPressed: back,
        ),
      },
      body: TestId(
        '$id.$state',
        child: status == api.VerificationStatus.approved
            ? _Approved(application: application)
            : _Waiting(application: application),
      ),
    );
  }
}

/// A small status chip: an icon and a mono label.
class _Chip extends StatelessWidget {
  const _Chip({
    required this.icon,
    required this.label,
    required this.color,
    required this.fill,
  });

  final IconData icon;
  final String label;
  final Color color;
  final Color fill;

  @override
  Widget build(BuildContext context) => Container(
    padding: const EdgeInsets.symmetric(
      horizontal: SolarisSpacing.s3,
      vertical: SolarisSpacing.s1,
    ),
    decoration: BoxDecoration(
      color: fill,
      borderRadius: BorderRadius.circular(SolarisRadius.full),
    ),
    child: Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Icon(icon, size: 14, color: color),
        const SizedBox(width: SolarisSpacing.s1),
        Text(label, style: context.type.monoS.copyWith(color: color)),
      ],
    ),
  );
}

class _Approved extends StatelessWidget {
  const _Approved({required this.application});

  final api.MyApplication application;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final me = AppScope.of(context).session.me?.username ?? '';
    final type = accountTypes.firstWhere(
      (info) => info.type == application.accountType,
    );
    return Semantics(
      container: true,
      label: "You're verified. Verified ${type.label.toLowerCase()}.",
      child: Column(
        children: [
          const SizedBox(height: SolarisSpacing.s6),
          Container(
            width: 120,
            height: 120,
            decoration: BoxDecoration(
              shape: BoxShape.circle,
              border: Border.all(color: colors.verifiedContainer),
            ),
            alignment: Alignment.center,
            child: Container(
              width: 88,
              height: 88,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                color: colors.verifiedContainer,
              ),
              alignment: Alignment.center,
              child: const BlueTick(size: 48),
            ),
          ),
          const SizedBox(height: SolarisSpacing.s5),
          _Chip(
            icon: Symbols.verified_rounded,
            label: 'VERIFIED',
            color: colors.verifiedText,
            fill: colors.verifiedContainer,
          ),
          const SizedBox(height: SolarisSpacing.s2),
          DisplayText(
            "You're verified",
            style: context.type.displayL,
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: SolarisSpacing.s1),
          if (me.isNotEmpty)
            Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Flexible(
                  child: Text(
                    me,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: context.type.titleM,
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s1),
                BlueTick(size: 18, accountType: application.accountType),
              ],
            ),
          const SizedBox(height: SolarisSpacing.s2),
          Container(
            padding: const EdgeInsets.symmetric(
              horizontal: SolarisSpacing.s3,
              vertical: SolarisSpacing.s1,
            ),
            decoration: BoxDecoration(
              color: colors.verifiedContainer,
              borderRadius: BorderRadius.circular(SolarisRadius.xs),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(type.icon, size: 16, color: colors.verifiedText),
                const SizedBox(width: SolarisSpacing.s1),
                Text(
                  type.label.toUpperCase(),
                  style: context.type.monoS.copyWith(
                    color: colors.verifiedText,
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: SolarisSpacing.s3),
          Text(
            'Your blue tick now shows next to your name everywhere on Solaris, and you can create public rooms.',
            textAlign: TextAlign.center,
            style: context.type.bodyL.copyWith(color: colors.textSecondary),
          ),
        ],
      ),
    );
  }
}

class _Waiting extends StatelessWidget {
  const _Waiting({required this.application});

  final api.MyApplication application;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final pending = application.status == api.VerificationStatus.pending;
    final rejected = application.status == api.VerificationStatus.rejected;
    final (icon, chip, title, text) = pending
        ? (
            Symbols.schedule_rounded,
            'PENDING',
            'Application sent',
            "We'll let you know when it's reviewed. Solaris works as usual in the meantime.",
          )
        : rejected
        ? (
            Symbols.info_rounded,
            'NOT APPROVED',
            'Not approved this time',
            "Thanks for applying. The team couldn't confirm the account from what was sent.",
          )
        : (
            Symbols.remove_moderator_rounded,
            'TICK REMOVED',
            'Your blue tick was removed',
            "Your account isn't verified any more, so you can't create new public rooms. Private rooms work as before.",
          );
    final tone = pending ? colors.warningText : colors.textSecondary;
    final fill = pending ? colors.warningContainer : colors.surface2;
    final reason = rejected
        ? application.rejectionReason
        : application.revocationReason;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Container(
          width: 56,
          height: 56,
          decoration: BoxDecoration(shape: BoxShape.circle, color: fill),
          child: Icon(icon, color: tone),
        ),
        const SizedBox(height: SolarisSpacing.s4),
        _Chip(icon: icon, label: chip, color: tone, fill: fill),
        const SizedBox(height: SolarisSpacing.s2),
        DisplayText(title, style: context.type.displayL),
        const SizedBox(height: SolarisSpacing.s2),
        Text(
          text,
          style: context.type.bodyL.copyWith(color: colors.textSecondary),
        ),
        const SizedBox(height: SolarisSpacing.s5),
        if (pending)
          _SentStub(application: application)
        else if (reason != null && reason.trim().isNotEmpty)
          Container(
            width: double.infinity,
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            decoration: BoxDecoration(
              color: colors.surface1,
              border: Border.all(color: colors.outlineSubtle),
              borderRadius: BorderRadius.circular(SolarisRadius.m),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'NOTE FROM THE SOLARIS TEAM',
                  style: context.type.monoS.copyWith(
                    color: colors.textTertiary,
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s1),
                TestId(
                  '${ScreenIds.verifiedStatus}.reason',
                  child: Text(reason, style: context.type.bodyL),
                ),
              ],
            ),
          ),
      ],
    );
  }
}

/// What was sent, as a ticket stub with "In review" on its torn edge.
class _SentStub extends StatelessWidget {
  const _SentStub({required this.application});

  final api.MyApplication application;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    Widget row(String name, String value, {int lines = 1}) => Padding(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s2),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            name,
            style: context.type.monoS.copyWith(color: colors.textTertiary),
          ),
          Text(
            value,
            maxLines: lines,
            overflow: TextOverflow.ellipsis,
            style: context.type.bodyL,
          ),
        ],
      ),
    );
    return Container(
      decoration: BoxDecoration(
        color: colors.surface1,
        borderRadius: BorderRadius.circular(SolarisRadius.ticket),
      ),
      child: IntrinsicHeight(
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Expanded(
              child: Padding(
                padding: const EdgeInsets.fromLTRB(
                  SolarisSpacing.s4,
                  SolarisSpacing.s4,
                  SolarisSpacing.s3,
                  SolarisSpacing.s2,
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    row('TYPE', accountTypeLabel(application.accountType)),
                    row('DESCRIPTION', application.description, lines: 2),
                    row('LINK', shownLink(application.link)),
                    row('SENT', shortDate(application.createdAt)),
                  ],
                ),
              ),
            ),
            VerticalDivider(
              width: 1,
              thickness: 1,
              color: colors.outlineStrong,
            ),
            SizedBox(
              width: 48,
              child: Center(
                child: RotatedBox(
                  quarterTurns: 1,
                  child: Text(
                    'IN REVIEW',
                    style: context.type.monoS.copyWith(
                      color: colors.textSecondary,
                    ),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
