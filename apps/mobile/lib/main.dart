import 'dart:async';

import 'package:flutter/widgets.dart';

import 'api/generated/solaris_api.dart';
import 'app/app.dart';
import 'app/app_scope.dart';
import 'core/api/api_client.dart';
import 'core/api/api_config.dart';
import 'core/api/token_refresher.dart';
import 'core/session/session_controller.dart';
import 'core/session/token_store.dart';
import 'theme/font_licenses.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  registerFontLicenses();
  final session = SessionController(SecureTokenStore());
  final baseUrl = ApiConfig.baseUrl();
  final dio = createDio(
    baseUrl: baseUrl,
    session: session,
    refresher: ApiTokenRefresher(AuthClient(createBaseDio(baseUrl: baseUrl))),
  );
  runApp(
    AppScope(
      session: session,
      api: SolarisApi(dio),
      child: SolarisApp(session: session),
    ),
  );
  unawaited(session.restore());
}
