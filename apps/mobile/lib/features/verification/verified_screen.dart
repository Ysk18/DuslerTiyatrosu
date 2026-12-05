import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'verification_form.dart';
import 'verification_parts.dart';

/// Rejected and removed ticks can apply again (FR-03.5); pending and approved cannot.
bool _canApply(MyApplication? app) =>
    app == null ||
    app.status == VerificationStatus.rejected ||
    app.status == VerificationStatus.revoked;

/// The verified account screen (WBS-3.3, FR-03.1, FR-03.2): the intro (M-VERIFIED-02), the
/// form (M-VERIFIED-03) and the latest application's status (M-VERIFIED-04), with the web
/// page's texts and rules. The tick itself is `UserName` (FR-03.4).
class VerifiedScreen extends StatefulWidget {
  const VerifiedScreen({super.key});

  @override
  State<VerifiedScreen> createState() => _VerifiedScreenState();
}

class _VerifiedScreenState extends State<VerifiedScreen> {
  bool _loaded = false;
  bool _loadFailed = false;
  MyApplication? _app;
  bool _formOpen = false;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      _load();
    }
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    try {
      final answer = await api.verification.myStatus();
      if (!mounted) return;
      setState(() {
        _app = answer.application;
        _loaded = true;
        _loadFailed = false;
        _formOpen = false;
      });
    } on DioException {
      if (mounted) setState(() => _loadFailed = true);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Verified account')),
      body: SafeArea(child: _body(context)),
    );
  }

  Widget _body(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    if (_loadFailed) {
      return Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        child: Text(
          'Something went wrong. Please try again in a moment.',
          style: text.bodyMedium?.copyWith(color: palette.textSecondary),
        ),
      );
    }
    if (!_loaded) return const Center(child: CircularProgressIndicator());
    final app = _app;
    if (_formOpen && _canApply(app)) {
      return VerificationForm(
        previous: app,
        onCancel: () => setState(() => _formOpen = false),
        onSent: (sent) => setState(() {
          _app = sent;
          _formOpen = false;
        }),
        onConflict: _load,
      );
    }
    if (app == null) {
      return _Intro(onApply: () => setState(() => _formOpen = true));
    }
    return _Status(app: app, onApply: () => setState(() => _formOpen = true));
  }
}

/// M-VERIFIED-02: what the tick is, who it is for, what it unlocks and what it doesn't do.
class _Intro extends StatelessWidget {
  const _Intro({required this.onApply});

  final VoidCallback onApply;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    return TestId(
      ScreenIds.verifiedIntro,
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const Eyebrow(),
            const SizedBox(height: SolarisSpacing.s1),
            Semantics(
              header: true,
              label: 'The blue tick',
              excludeSemantics: true,
              child: Text('THE BLUE TICK', style: text.displaySmall),
            ),
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              'It shows people that a film club, cinema, festival or critic on Solaris is the real one.',
              style: text.bodyMedium?.copyWith(color: palette.textSecondary),
            ),
            const SectionTitle("Who it's for"),
            for (final (_, _, label, description) in accountTypes)
              Padding(
                padding: const EdgeInsets.only(bottom: SolarisSpacing.s3),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(label, style: text.titleSmall),
                    Text(
                      description,
                      style: text.bodySmall?.copyWith(
                        color: palette.textSecondary,
                      ),
                    ),
                  ],
                ),
              ),
            const SectionTitle('What it unlocks'),
            const Point(
              'Create public rooms that anyone can find and join',
              yes: true,
            ),
            const Point('A blue tick next to your name, everywhere', yes: true),
            const Point(
              'Your account type on your cinema, like "Film club"',
              yes: true,
            ),
            const SectionTitle("What it doesn't do"),
            const Point(
              "It doesn't change matching, privacy or recommendations",
              yes: false,
            ),
            const Point("It isn't for personal or fan accounts", yes: false),
            const SizedBox(height: SolarisSpacing.s6),
            TestId(
              '${ScreenIds.verifiedIntro}.apply',
              child: FilledButton(
                onPressed: onApply,
                child: const Text('Apply'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// M-VERIFIED-04: the latest application's status, with "Apply again" when allowed.
class _Status extends StatelessWidget {
  const _Status({required this.app, required this.onApply});

  final MyApplication app;
  final VoidCallback onApply;

  @override
  Widget build(BuildContext context) {
    return TestId(
      ScreenIds.verifiedStatus,
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const Eyebrow(),
            const SizedBox(height: SolarisSpacing.s3),
            StatusCard(app: app),
            if (_canApply(app)) ...[
              const SizedBox(height: SolarisSpacing.s6),
              TestId(
                '${ScreenIds.verifiedStatus}.apply-again',
                child: OutlinedButton(
                  onPressed: onApply,
                  child: const Text('Apply again'),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
