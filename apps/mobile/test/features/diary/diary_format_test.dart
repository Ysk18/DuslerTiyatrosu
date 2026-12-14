import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/core/api/api_error.dart';
import 'package:solaris/features/diary/diary_format.dart';

DioException _answer(int status, String code, String message) => DioException(
  requestOptions: RequestOptions(),
  response: Response(
    requestOptions: RequestOptions(),
    statusCode: status,
    data: {
      'error': {'code': code, 'message': message},
    },
  ),
);

void main() {
  test('isoDay writes the day the API expects', () {
    expect(isoDay(DateTime(2026, 3, 7, 23, 59)), '2026-03-07');
    expect(isoDay(DateTime(2026, 12, 25)), '2026-12-25');
  });

  test('watchDate reads a day like the web', () {
    expect(watchDate('2026-11-05'), '5 Nov 2026');
    expect(watchDate('2026-01-31'), '31 Jan 2026');
  });

  test('starsText shows half stars', () {
    expect(starsText(3.5), '★★★½');
    expect(starsText(5), '★★★★★');
    expect(starsText(0.5), '½');
  });

  test('starsNumber drops a needless .0', () {
    expect(starsNumber(4), '4');
    expect(starsNumber(4.0), '4');
    expect(starsNumber(4.5), '4.5');
  });

  test('failureText keeps API reasons and hides the rest', () {
    expect(
      failureText(_answer(422, 'validation', 'Too long.'), 'Generic.'),
      'Too long.',
    );
    expect(
      failureText(_answer(409, 'conflict', 'Already there.'), 'Generic.'),
      'Already there.',
    );
    expect(
      failureText(_answer(429, 'rate_limited', 'x'), 'Generic.'),
      'Too many changes at once. Wait a moment and try again.',
    );
    expect(
      failureText(_answer(500, 'internal', 'Boom.'), 'Generic.'),
      'Generic.',
    );
    expect(
      failureText(
        const ApiError(status: null, code: 'network', message: 'x'),
        'Generic.',
      ),
      'Generic.',
    );
  });
}
