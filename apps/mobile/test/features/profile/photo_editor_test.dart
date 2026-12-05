import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/features/profile/photo_editor.dart';

import 'harness.dart';

const lobbyOfAda = 'GET /api/profiles/ada';
const shelvesOfAda = 'GET /api/profiles/ada/shelves';
const myAccount = 'GET /api/auth/me';
const upload = 'PUT /api/profiles/me/photo';

final jpeg = Uint8List.fromList([0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3, 4]);

/// Opens ada's own cinema; the photo picker answers [picked].
Future<FakeApi> openOwn(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes, {
  Uint8List? picked,
  String viewer = 'ada',
}) async {
  final sources = <PhotoSource>[];
  pickPhoto = (source) async {
    sources.add(source);
    return picked;
  };
  addTearDown(() => pickPhoto = pickWithImagePicker);
  final api = FakeApi({
    myAccount: [ok(me(viewer))],
    shelvesOfAda: [ok(shelves([]))],
    'GET /api/profiles/ada/photo': [bytes(onePixelPng, 'image/png')],
    ...routes,
  });
  await pumpAt(tester, '/u/ada', api);
  return api;
}

Future<void> choose(WidgetTester tester, String option) async {
  await tester.tap(byId('M-PROFILE-02.change-photo'));
  await tester.pumpAndSettle();
  expect(byId('M-PROFILE-03'), findsOneWidget);
  await tester.tap(byId('M-PROFILE-03.$option'));
  await settle(tester);
}

void main() {
  group('photoProblem', () {
    test('accepts JPEG, PNG and WebP up to 5 MB', () {
      expect(photoProblem(jpeg), isNull);
      expect(photoProblem(Uint8List.fromList(onePixelPng)), isNull);
      final webp = Uint8List.fromList([
        ...'RIFF'.codeUnits,
        0,
        0,
        0,
        0,
        ...'WEBP'.codeUnits,
        ...'VP8 '.codeUnits, //
      ]);
      expect(photoProblem(webp), isNull);
    });

    test('refuses other types by their bytes', () {
      final gif = Uint8List.fromList('GIF89a......'.codeUnits);
      expect(photoProblem(gif), 'Use a JPEG, PNG or WebP image.');
      expect(photoProblem(Uint8List(0)), 'Use a JPEG, PNG or WebP image.');
    });

    test('refuses a file over 5 MB', () {
      final big = Uint8List(photoMaxBytes + 1)..setAll(0, jpeg);
      expect(
        photoProblem(big),
        'This photo is over 5 MB. Choose a smaller one.',
      );
      final limit = Uint8List(photoMaxBytes)..setAll(0, jpeg);
      expect(photoProblem(limit), isNull);
    });
  });

  testWidgets('the owner uploads a photo from the library (M-PROFILE-03)', (
    tester,
  ) async {
    final api = await openOwn(tester, {
      lobbyOfAda: [ok(lobby()), ok(lobby(photoVersion: 'v2'))],
      upload: [
        ok({'photo_version': 'v2'}),
      ],
    }, picked: jpeg);

    expect(byId('M-PROFILE-03.remove'), findsNothing);
    await choose(tester, 'library');

    expect(api.bodies[upload], jpeg);
    expect(find.text('Your lobby is saved'), findsOneWidget);
    expect(api.requests, contains('GET /api/profiles/ada/photo?v=v2'));
  });

  testWidgets('a file of the wrong type is refused before any upload', (
    tester,
  ) async {
    final api = await openOwn(tester, {
      lobbyOfAda: [ok(lobby())],
    }, picked: Uint8List.fromList('GIF89a......'.codeUnits));

    await choose(tester, 'library');

    expect(find.text('Use a JPEG, PNG or WebP image.'), findsOneWidget);
    expect(api.requests, isNot(contains(upload)));
  });

  testWidgets('a photo the server refuses shows its reason', (tester) async {
    await openOwn(tester, {
      lobbyOfAda: [ok(lobby())],
      upload: [
        refused(422, 'validation', 'Animated images can’t be profile photos.'),
      ],
    }, picked: jpeg);

    await choose(tester, 'camera');

    expect(
      find.text('Animated images can’t be profile photos.'),
      findsOneWidget,
    );
    expect(byId('M-PROFILE-02.photo-retry'), findsNothing);
  });

  testWidgets('a failed upload keeps the photo for Try again', (tester) async {
    final api = await openOwn(tester, {
      lobbyOfAda: [ok(lobby()), ok(lobby(photoVersion: 'v3'))],
      upload: [
        refused(503, 'unavailable', 'Down.'),
        ok({'photo_version': 'v3'}),
      ],
    }, picked: jpeg);

    await choose(tester, 'library');
    expect(
      find.text('Your photo is kept. Check your connection and try again.'),
      findsOneWidget,
    );

    await tester.tap(byId('M-PROFILE-02.photo-retry'));
    await settle(tester);

    expect(api.requests.where((request) => request == upload), hasLength(2));
    expect(find.text('Your lobby is saved'), findsOneWidget);
    expect(byId('M-PROFILE-02.photo-retry'), findsNothing);
  });

  testWidgets('a cancelled pick changes nothing', (tester) async {
    final api = await openOwn(tester, {
      lobbyOfAda: [ok(lobby())],
    });

    await choose(tester, 'library');

    expect(api.requests, isNot(contains(upload)));
    expect(byId('M-PROFILE-03'), findsNothing);
  });

  testWidgets('the owner removes the photo', (tester) async {
    final api = await openOwn(tester, {
      lobbyOfAda: [ok(lobby(photoVersion: 'v1')), ok(lobby())],
      'DELETE /api/profiles/me/photo': [noContent()],
    });

    await choose(tester, 'remove');

    expect(api.requests, contains('DELETE /api/profiles/me/photo'));
    expect(find.text('Photo removed'), findsOneWidget);
  });

  testWidgets('a visitor cannot change the photo', (tester) async {
    await openOwn(tester, {
      lobbyOfAda: [ok(lobby())],
    }, viewer: 'deniz');

    expect(byId('M-PROFILE-01.photo'), findsOneWidget);
    expect(byId('M-PROFILE-01.change-photo'), findsNothing);
  });
}
