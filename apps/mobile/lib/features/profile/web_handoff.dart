import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../app/app_scope.dart';
import '../../core/api/api_config.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';

/// Opens [uri] outside the app; `false` when nothing could open it.
typedef OpenLink = Future<bool> Function(Uri uri);

Future<bool> openInBrowser(Uri uri) =>
    launchUrl(uri, mode: LaunchMode.externalApplication);

/// How the hand-off opens the browser; tests replace it.
OpenLink openLink = openInBrowser;

/// The statistics page of the web app with a one-time hand-off code (FR-01.20, identity spec
/// §8.6): `{web}/stats#code=…`. The code goes in the fragment, which browsers never send to a
/// server or put in a `Referer`; the web page exchanges it for a session and removes it.
Uri statsOnWebUri(String webBaseUrl, String code) {
  final base = Uri.parse(webBaseUrl);
  final path = base.path.endsWith('/') ? base.path : '${base.path}/';
  return base.replace(path: '${path}stats', fragment: 'code=$code');
}

/// Asks the API for a hand-off code (`POST /api/auth/web-handoff`, valid 60 seconds, used once)
/// and opens the statistics page in the browser, already logged in. Shows a toast when the
/// request fails or no browser opens. The code is never logged, shown or stored (SEC-MOB-05).
Future<void> openStatsOnWeb(BuildContext context, {String? webBaseUrl}) async {
  final api = AppScope.of(context).api;
  final base = webBaseUrl ?? ApiConfig.webBaseUrl();
  try {
    final handoff = await api.auth.webHandoff();
    final opened = await openLink(statsOnWebUri(base, handoff.code))
        .catchError((Object _) => false);
    if (!opened && context.mounted) {
      showToast(context, "Couldn't open the browser.", kind: ToastKind.error);
    }
  } on DioException catch (error) {
    final apiError = ApiError.from(error);
    if (!context.mounted) return;
    // Only app sessions issue codes (SEC-ID-05); an older app session gets `404`, which a new
    // login fixes.
    showToast(
      context,
      apiError.status == 404
          ? 'Log in again to open statistics on the web.'
          : apiError.message,
      kind: ToastKind.error,
    );
  }
}

/// "Your year in film · Opens in browser" on the owner's cinema
/// (M-PROFILE-02.web-statistics). The yearly statistics are web only (FR-08.9, NFR-20).
class YearInFilmCard extends StatefulWidget {
  const YearInFilmCard({super.key, required this.id, this.webBaseUrl});

  /// The card's test id (`M-PROFILE-02.year-in-film`).
  final String id;
  final String? webBaseUrl;

  @override
  State<YearInFilmCard> createState() => _YearInFilmCardState();
}

class _YearInFilmCardState extends State<YearInFilmCard> {
  bool _busy = false;

  Future<void> _open() async {
    if (_busy) return;
    setState(() => _busy = true);
    try {
      await openStatsOnWeb(context, webBaseUrl: widget.webBaseUrl);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final year = profileClock().year;
    return withTestId(
      widget.id,
      Semantics(
        link: true,
        label: 'Your year in film $year, opens in browser',
        excludeSemantics: true,
        onTap: _busy ? null : _open,
        child: Material(
          color: colors.dangerContainer,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(SolarisRadius.l),
            side: BorderSide(color: colors.accentText, width: 1.5),
          ),
          clipBehavior: Clip.antiAlias,
          child: InkWell(
            onTap: _busy ? null : _open,
            child: Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s4,
                vertical: SolarisSpacing.s4,
              ),
              child: Row(
                children: [
                  Text(
                    '$year',
                    style: type.displayXl.copyWith(color: colors.accentText),
                  ),
                  const SizedBox(width: SolarisSpacing.s4),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text('Your year in film', style: type.titleM),
                        const SizedBox(height: 2),
                        Row(
                          children: [
                            Flexible(
                              child: Text(
                                'Opens in browser',
                                style: type.bodyM.copyWith(
                                  color: colors.textSecondary,
                                ),
                              ),
                            ),
                            const SizedBox(width: SolarisSpacing.s1),
                            Icon(
                              Symbols.open_in_new_rounded,
                              size: 16,
                              color: colors.textSecondary,
                            ),
                          ],
                        ),
                      ],
                    ),
                  ),
                  if (_busy)
                    SizedBox.square(
                      dimension: 20,
                      child: CircularProgressIndicator(
                        strokeWidth: 2,
                        color: colors.accentText,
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
