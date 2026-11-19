import 'package:dio/dio.dart';

/// An API error.
class ApiError {
  ApiError.from(DioException error) {
    throw UnimplementedError();
  }

  int? get status => throw UnimplementedError();
  String get code => throw UnimplementedError();
  String get message => throw UnimplementedError();
  bool get isNetwork => throw UnimplementedError();
}
