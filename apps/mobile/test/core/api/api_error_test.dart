import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/core/api/api_config.dart';
import 'package:solaris/core/api/api_error.dart';

DioException _failed(int status, Object? body) {
  final request = RequestOptions(path: '/api/x');
  return DioException.badResponse(
    statusCode: status,
    requestOptions: request,
    response: Response(requestOptions: request, statusCode: status, data: body),
  );
}

void main() {
  test('reads the error contract of the API', () {
    final error = ApiError.from(
      _failed(422, {
        'error': {'code': 'validation', 'message': 'Enter the title.'},
      }),
    );
    expect(error.status, 422);
    expect(error.code, 'validation');
    expect(error.message, 'Enter the title.');
    expect(error.isNetwork, isFalse);
  });

  test('a body outside the contract is an unknown error', () {
    final error = ApiError.from(_failed(502, '<html>Bad gateway</html>'));
    expect(error.status, 502);
    expect(error.code, 'unknown');
  });

  test('no answer at all is a network error', () {
    final error = ApiError.from(
      DioException.connectionError(
        requestOptions: RequestOptions(path: '/api/x'),
        reason: 'x',
      ),
    );
    expect(error.isNetwork, isTrue);
    expect(error.status, isNull);
  });

  test('emulators reach the dev proxy on the host', () {
    expect(ApiConfig.devBaseUrl(android: true), 'http://10.0.2.2:8080');
    expect(ApiConfig.devBaseUrl(android: false), 'http://localhost:8080');
  });

  test('a rate limit carries the wait from Retry-After (seconds)', () {
    final request = RequestOptions(path: '/api/auth/login');
    final error = ApiError.from(
      DioException.badResponse(
        statusCode: 429,
        requestOptions: request,
        response: Response(
          requestOptions: request,
          statusCode: 429,
          headers: Headers.fromMap({
            'retry-after': ['42'],
          }),
          data: {
            'error': {'code': 'rate_limited', 'message': 'too many requests'},
          },
        ),
      ),
    );
    expect(error.retryAfter, const Duration(seconds: 42));
  });

  test('other errors have no wait', () {
    expect(ApiError.from(_failed(422, null)).retryAfter, isNull);
  });

  test(
    'the web address defaults to the API address (one origin behind Caddy)',
    () {
      expect(ApiConfig.webBaseUrl(), ApiConfig.baseUrl());
    },
  );
}
