import 'dart:async';
import 'dart:convert';
import 'dart:typed_data';

import 'package:dio/dio.dart';

typedef Handler = FutureOr<ResponseBody> Function(RequestOptions request);

/// Answers requests from [handler] and records them.
class FakeAdapter implements HttpClientAdapter {
  FakeAdapter(this.handler);

  Handler handler;
  final requests = <RequestOptions>[];

  @override
  Future<ResponseBody> fetch(
    RequestOptions options,
    Stream<Uint8List>? requestStream,
    Future<void>? cancelFuture,
  ) async {
    requests.add(options);
    return handler(options);
  }

  @override
  void close({bool force = false}) {}
}

ResponseBody json(int status, Object body) => ResponseBody.fromString(
  jsonEncode(body),
  status,
  headers: {
    Headers.contentTypeHeader: [Headers.jsonContentType],
  },
);

ResponseBody apiError(int status, String code, [String message = 'message']) =>
    json(status, {
      'error': {'code': code, 'message': message},
    });

String? bearerOf(RequestOptions request) =>
    (request.headers['Authorization'] as String?)?.replaceFirst('Bearer ', '');
