import 'package:flutter/material.dart';

import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// W/M-SYSTEM-02 inside a catalogue screen: the screen could not be loaded.
class LoadFailed extends StatelessWidget {
  const LoadFailed({super.key, required this.screenId, required this.retry});

  /// The screen's design ID; the button is `<screenId>.try-again`.
  final String screenId;
  final VoidCallback retry;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return Padding(
      padding: const EdgeInsets.all(SolarisSpacing.s6),
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(
            "Couldn't load this.",
            style: text.titleLarge,
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            'Check your connection and try again.',
            style: text.bodyMedium?.copyWith(
              color: context.palette.textSecondary,
            ),
            textAlign: TextAlign.center,
          ),
          const SizedBox(height: SolarisSpacing.s6),
          TestId(
            '$screenId.try-again',
            child: FilledButton(
              onPressed: retry,
              child: const Text('Try again'),
            ),
          ),
        ],
      ),
    );
  }
}

/// Required by TMDB's terms on every screen with its data (NFR-28); `<screenId>.attribution`.
class TmdbAttribution extends StatelessWidget {
  const TmdbAttribution({super.key, required this.screenId});

  /// The design ID of the screen that shows it.
  final String screenId;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return TestId(
      '$screenId.attribution',
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Divider(color: palette.outlineSubtle),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            'This product uses the TMDB API but is not endorsed or certified by TMDB.',
            style: Theme.of(context).textTheme.bodySmall
                ?.copyWith(color: palette.textTertiary),
          ),
        ],
      ),
    );
  }
}
