import 'package:dio/dio.dart';

import '../session/session_controller.dart';
import 'auth_interceptor.dart';
import 'token_refresher.dart';

/// The app's HTTP client. Wrap it in the generated `SolarisApi` (`lib/api/generated`) to call
/// the API. It never logs requests or bodies (NFR-09).
Dio createDio({
  required String baseUrl,
  required SessionController session,
  required TokenRefresher refresher,
}) {
  final dio = createBaseDio(baseUrl: baseUrl);
  dio.interceptors.add(
    AuthInterceptor(session: session, refresher: refresher, dio: dio),
  );
  return dio;
}

/// The same settings without the session: no access token and no refresh on 401. The token
/// refresher uses it, so a refresh never starts another refresh.
Dio createBaseDio({required String baseUrl}) => Dio(
  BaseOptions(
    baseUrl: baseUrl,
    connectTimeout: const Duration(seconds: 10),
    receiveTimeout: const Duration(seconds: 20),
    headers: {
      // The API then returns the refresh token in the body, not as a cookie (ADR 0013).
      'X-Client': 'mobile',
      'Accept': 'application/json',
    },
  ),
);
