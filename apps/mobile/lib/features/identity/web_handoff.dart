import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../app/app_scope.dart';
import '../../core/api/api_config.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';

/// Opens a link outside the app: the platform's app when it handles the link, the browser
/// otherwise. Tests give their own.
typedef OpenLink = Future<bool> Function(Uri uri);

Future<bool> openExternally(Uri uri) =>
    launchUrl(uri, mode: LaunchMode.externalApplication);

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
Future<void> openStatsOnWeb(
  BuildContext context, {
  String? webBaseUrl,
  OpenLink openLink = openExternally,
}) async {
  final api = AppScope.of(context).api;
  final base = webBaseUrl ?? ApiConfig.webBaseUrl();
  String? problem;
  try {
    final handoff = await api.auth.webHandoff();
    final uri = statsOnWebUri(base, handoff.code);
    final opened = await openLink(uri).catchError((Object _) => false);
    if (!opened) problem = "Couldn't open the browser.";
  } on DioException catch (error) {
    final apiError = ApiError.from(error);
    // Only app sessions issue codes (SEC-ID-05); an app session from before that rule counts as
    // a web one and gets `404`, which a new login fixes.
    problem = apiError.status == 404
        ? 'Log in again to open statistics on the web.'
        : apiError.message;
  }
  if (problem != null && context.mounted) {
    showToast(context, problem, kind: ToastKind.error);
  }
}

/// "Open statistics on the web": the place that links to statistics (the "Your year in film"
/// card on the own cinema, FR-08.9, the profile area) puts this button there with its own
/// design ID.
class OpenStatsOnWebButton extends StatefulWidget {
  const OpenStatsOnWebButton({
    super.key,
    required this.id,
    this.label = 'Open statistics on the web',
    this.webBaseUrl,
    this.openLink = openExternally,
    this.expand = false,
  });

  final String id;
  final String label;

  /// The web app's address; [ApiConfig.webBaseUrl] when not given.
  final String? webBaseUrl;
  final OpenLink openLink;
  final bool expand;

  @override
  State<OpenStatsOnWebButton> createState() => _OpenStatsOnWebButtonState();
}

class _OpenStatsOnWebButtonState extends State<OpenStatsOnWebButton> {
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
  Widget build(BuildContext context) => Button.secondary(
    id: widget.id,
    label: widget.label,
    icon: Symbols.open_in_new_rounded,
    loading: _busy,
    expand: widget.expand,
    onPressed: _open,
  );
}
