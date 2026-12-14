import 'package:flutter/material.dart';

import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import '../account/web_handoff.dart';
import '../catalog/film_screen.dart' show OpenLink, openExternally;

/// "Your year in film · Opens in browser" on the owner's cinema (M-PROFILE-02.web-statistics).
/// The yearly statistics are web only (FR-08.9, NFR-20): the card opens the web statistics page
/// already logged in through a one-time hand-off code (FR-01.20, [openStatsOnWeb]).
class YearInFilmCard extends StatefulWidget {
  const YearInFilmCard({
    super.key,
    required this.id,
    this.today = DateTime.now,
    this.webBaseUrl,
    this.openLink = openExternally,
  });

  /// The card's test id (`<screen>.year-in-film`).
  final String id;

  /// The clock, for tests: the card shows this year.
  final DateTime Function() today;

  /// The web app's address; `ApiConfig.webBaseUrl()` when not given.
  final String? webBaseUrl;
  final OpenLink openLink;

  @override
  State<YearInFilmCard> createState() => _YearInFilmCardState();
}

class _YearInFilmCardState extends State<YearInFilmCard> {
  bool _busy = false;

  Future<void> _open() async {
    if (_busy) return;
    setState(() => _busy = true);
    try {
      await openStatsOnWeb(
        context,
        webBaseUrl: widget.webBaseUrl,
        openLink: widget.openLink,
      );
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;
    final text = theme.textTheme;
    return TestId(
      widget.id,
      child: Semantics(
        link: true,
        label: 'Year in film, opens in browser',
        excludeSemantics: true,
        child: Card(
          margin: EdgeInsets.zero,
          color: scheme.primaryContainer,
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: _busy ? null : _open,
            child: Padding(
              padding: const EdgeInsets.all(SolarisSpacing.s4),
              child: Row(
                children: [
                  Text(
                    '${widget.today().year}',
                    style: text.headlineMedium?.copyWith(
                      color: scheme.secondary,
                    ),
                  ),
                  const SizedBox(width: SolarisSpacing.s4),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text('Your year in film', style: text.titleMedium),
                        Text(
                          'Opens in browser',
                          style: text.bodySmall?.copyWith(
                            color: scheme.onSurfaceVariant,
                          ),
                        ),
                      ],
                    ),
                  ),
                  if (_busy)
                    const SizedBox.square(
                      dimension: SolarisSpacing.s6,
                      child: CircularProgressIndicator(),
                    )
                  else
                    Icon(Icons.open_in_new, color: scheme.onSurfaceVariant),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
