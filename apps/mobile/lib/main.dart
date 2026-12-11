import 'dart:async';

import 'package:flutter/widgets.dart';

import 'api/generated/solaris_api.dart';
import 'app/app.dart';
import 'app/app_scope.dart';
import 'core/api/api_client.dart';
import 'core/api/api_config.dart';
import 'core/api/token_refresher.dart';
import 'core/live/live_connection.dart';
import 'core/session/google_auth.dart';
import 'core/session/session_controller.dart';
import 'core/session/token_store.dart';
import 'features/notification/notification_center.dart';
import 'theme/font_licenses.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  registerFontLicenses();
  final baseUrl = ApiConfig.baseUrl();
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
      google: PluginGoogleAuth(),
      child: SolarisApp(session: session),
    ),
  );
  unawaited(session.restore());
}
