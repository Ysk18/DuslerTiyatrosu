import 'package:dio/dio.dart';

/// A failed API call as the screens show it. The API always answers
/// `{"error": {"code": "...", "message": "..."}}` (CLAUDE.md, Errors); the message is meant for
/// the user.
class ApiError implements Exception {
  const ApiError({
    required this.status,
    required this.code,
    required this.message,
    this.retryAfter,
  });

  factory ApiError.from(DioException error) {
    final response = error.response;
    if (response == null) {
      return const ApiError(
        status: null,
        code: 'network',
        message: "Couldn't reach Solaris. Check your connection and try again.",
      );
    }
    final body = response.data;
    if (body is Map && body['error'] is Map) {
      final details = body['error'] as Map;
      final code = details['code'];
      final message = details['message'];
      if (code is String && message is String) {
        return ApiError(
          status: response.statusCode,
          code: code,
          message: message,
          retryAfter: _retryAfter(response),
        );
      }
    }
    return ApiError(
      status: response.statusCode,
      code: 'unknown',
      message: 'Something went wrong. Try again.',
    );
  }

  /// The HTTP status; `null` when no answer arrived.
  final int? status;

  /// The error code of the API (`validation`, `not_found`, `rate_limited`, …), or `network` and
  /// `unknown` from the app.
  final String code;
  final String message;

  /// How long to wait before trying again: the `Retry-After` header of a `429` (whole seconds).
  final Duration? retryAfter;

  bool get isNetwork => status == null;

  static Duration? _retryAfter(Response<Object?> response) {
    final seconds = int.tryParse(response.headers.value('retry-after') ?? '');
    return seconds == null || seconds < 0 ? null : Duration(seconds: seconds);
  }

  @override
  String toString() => 'ApiError($status, $code)';
}
