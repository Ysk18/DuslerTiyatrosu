import 'dart:async';

import 'package:flutter/widgets.dart';

import 'api/generated/solaris_api.dart';
import 'app/app.dart';
import 'app/app_scope.dart';
import 'app/app_shell.dart';
import 'app/connection.dart';
import 'app/data_changes.dart';
import 'app/notification_center.dart';
import 'core/api/api_client.dart';
import 'core/api/api_config.dart';
import 'core/api/token_refresher.dart';
import 'core/live/live_connection.dart';
import 'core/session/google_auth.dart';
import 'core/session/session_controller.dart';
import 'core/session/token_store.dart';
import 'theme/font_licenses.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  registerFontLicenses();
  final baseUrl = ApiConfig.baseUrl();
  // Checked at start too, so a release build with a plain http web address never runs.
  ApiConfig.webBaseUrl();
  // Log in, log out and refresh carry no session and never start a refresh.
  final sessionless = AuthClient(createBaseDio(baseUrl: baseUrl));
  final session = SessionController(SecureTokenStore(), auth: sessionless);
  final dio = createDio(
    baseUrl: baseUrl,
    session: session,
    refresher: ApiTokenRefresher(sessionless),
  );
  final api = SolarisApi(dio);
  final live = LiveConnection(
    session: session,
    baseUrl: baseUrl,
    ticket: () async => (await api.auth.wsTicket()).ticket,
  );
  // The offline banner and the re-sync when the app is back (UI-178).
  final connection = ConnectionMonitor(live: live.state);
  dio.interceptors.add(connection.interceptor);
  // Tells the screens below what a write changed.
  final changes = DataChanges();
  dio.interceptors.add(changes.interceptor);
  WidgetsBinding.instance.addObserver(live);
  final notifications = NotificationCenter(
    session: session,
    api: api.notification,
    live: live,
  );
  runApp(
    AppScope(
      session: session,
      api: api,
      live: live,
      notifications: notifications,
      connection: connection,
      changes: changes,
      badges: ShellBadges(session: session, chat: api.chat, live: live),
      google: PluginGoogleAuth(),
      child: SolarisApp(session: session),
    ),
  );
  unawaited(session.restore());
}
