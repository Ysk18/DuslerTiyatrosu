import 'dart:async';

import 'package:flutter/widgets.dart';

import 'app/app.dart';
import 'core/session/session_controller.dart';
import 'core/session/token_store.dart';
import 'theme/font_licenses.dart';

void main() {
  WidgetsFlutterBinding.ensureInitialized();
  registerFontLicenses();
  final session = SessionController(SecureTokenStore());
  runApp(SolarisApp(session: session));
  unawaited(session.restore());
}
