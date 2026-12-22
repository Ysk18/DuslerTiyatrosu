import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/core/api/conversations.dart';

import 'fake_http.dart';

SolarisApi _api(Handler handler) => SolarisApi(
  Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = FakeAdapter(handler),
);

Map<String, Object?> _opened(String room, {required bool created}) => {
  'room': room,
  'kind': 'direct',
  'role': 'member',
  'created': created,
};

void main() {
  group('openConversation (UI-028, BG-CHAT-02)', () {
    test('an existing conversation (200) answers its room', () async {
      final api = _api(
        (request) => json(200, _opened('r-old', created: false)),
      );
      expect(await openConversation(api, 'u-deniz'), 'r-old');
    });

    test('a new conversation (200, created) answers its room too', () async {
      String? asked;
      final api = _api((request) {
        asked = '${request.method} ${request.path} ${request.data}';
        return json(200, _opened('r-new', created: true));
      });
      expect(await openConversation(api, 'u-deniz'), 'r-new');
      expect(asked, contains('POST /api/conversations'));
      expect(asked, contains('u-deniz'));
    });

    test('a refusal still fails', () async {
      final api = _api((request) => apiError(404, 'not_found'));
      await expectLater(
        openConversation(api, 'u-gone'),
        throwsA(isA<DioException>()),
      );
    });
  });
}
