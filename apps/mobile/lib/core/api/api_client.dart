import 'package:dio/dio.dart';

import '../session/session_controller.dart';
import 'token_refresher.dart';

/// The app's HTTP client.
Dio createDio({
  required String baseUrl,
  required SessionController session,
  required TokenRefresher refresher,
}) => throw UnimplementedError();
