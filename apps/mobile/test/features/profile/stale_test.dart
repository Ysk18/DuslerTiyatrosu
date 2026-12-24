import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/connection.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/features/profile/data.dart';
import 'package:solaris/features/profile/photo.dart';

import 'fixtures.dart';

/// What the profile screens show after something changed elsewhere: another account, another
/// page, a lost connection (UI audit 2026-12-23).
void main() {
  setUp(() {
    resetPhotoFlow();
    profileClock = () => DateTime(2026, 12, 16, 12);
  });
  tearDown(() {
    pickPhoto = pickWithImagePicker;
    cropPhoto = openCropScreen;
    profileClock = DateTime.now;
  });

  Future<void> back(WidgetTester tester) async {
    GoRouter.of(screenContext(tester)).pop();
    await tester.pumpAndSettle();
  }

  int gets(TestApp app, String path) => sent(app, 'GET', path).length;

  group('the photo of the former account (MCA-015)', () {
    Future<TestApp> failedUpload(WidgetTester tester) async {
      pickPhoto = (_) async => pngBytes;
      cropPhoto = (_, _) async => pngBytes;
      final app = await signedIn(
        tester,
        safetyApi({...cinemaRoutes(), 'PUT /api/profiles/me/photo': offline}),
        at: '/profile',
      );
      await tapId(tester, 'M-PROFILE-02.change-photo');
      await tapId(tester, 'M-PROFILE-03.library');
      expect(findText("Upload didn't finish"), findsOneWidget);
      Navigator.of(tester.element(findText("Upload didn't finish"))).pop();
      await tester.pumpAndSettle();
      return app;
    }

    testWidgets('a photo that did not go up is not shown as my photo; Change '
        'photo offers it again', (tester) async {
      await failedUpload(tester);
      expect(bySemantics('ece has no profile photo'), findsOneWidget);
      await tapId(tester, 'M-PROFILE-02.change-photo');
      expect(findText("Upload didn't finish"), findsOneWidget);
    });

    testWidgets('logging out forgets it', (tester) async {
      final app = await failedUpload(tester);
      expect(photoUploads.bytes, isNotNull);
      await app.session.end(SessionEnd.loggedOut);
      await tester.pumpAndSettle();
      expect(photoUploads.bytes, isNull);
      expect(photoUploads.failed, isFalse);
    });

    testWidgets('an upload that fails after the log out keeps nothing', (
      tester,
    ) async {
      pickPhoto = (_) async => pngBytes;
      cropPhoto = (_, _) async => pngBytes;
      final answer = Completer<ResponseBody>();
      final app = await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(),
          'PUT /api/profiles/me/photo': (_) => answer.future,
        }),
        at: '/profile',
      );
      await tester.tap(byId('M-PROFILE-02.change-photo'));
      await tester.pumpAndSettle();
      await tester.tap(byId('M-PROFILE-03.library'));
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pump(const Duration(milliseconds: 400));
      expect(photoUploads.uploading, isTrue);
      await app.session.end(SessionEnd.expired);
      answer.complete(apiError(500, 'internal'));
      await tester.pumpAndSettle();
      expect(photoUploads.bytes, isNull);
      expect(photoUploads.failed, isFalse);
    });

    testWidgets(
      'Undo of a removed photo does not give it to the next account',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi({
            ...cinemaRoutes(lobbyJson: lobby(photo: 'v1')),
            'GET /api/profiles/ece/photo': (_) =>
                ResponseBody.fromBytes(pngBytes, 200),
            'DELETE /api/profiles/me/photo': (_) => noContent(),
            'PUT /api/profiles/me/photo': (_) =>
                json(200, {'photo_version': 'v2'}),
          }),
          at: '/profile',
        );
        await tapId(tester, 'M-PROFILE-02.change-photo');
        await tapId(tester, 'M-PROFILE-03.remove');
        final undo = tester.widget<SnackBarAction>(find.byType(SnackBarAction));
        await app.session.end(SessionEnd.loggedOut);
        await app.session.signIn(storedTokens);
        await tester.pumpAndSettle();
        undo.onPressed();
        await tester.pumpAndSettle();
        expect(sent(app, 'PUT', '/api/profiles/me/photo'), isEmpty);
      },
    );
  });

  group('back on a screen', () {
    testWidgets('my cinema follows a new username (MCA-006)', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(),
          ...cinemaRoutes(
            username: 'yeni',
            lobbyJson: lobby(username: 'yeni'),
          ),
        }),
        at: '/profile',
      );
      expect(find.text('@ece'), findsOneWidget);
      await app.go(tester, '/home');
      app.session.updateMe(Me.fromJson(meJson(username: 'yeni')));
      await app.go(tester, '/profile');
      expect(find.text('@yeni'), findsOneWidget);
    });

    testWidgets('a list deleted from my cinema leaves it (MCA-007)', (
      tester,
    ) async {
      var there = true;
      await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(
            lists: (_) => json(
              200,
              listsPage([if (there) listSummary('l1', 'Rainy day')]),
            ),
          ),
          'GET /api/lists/l1': (_) => json(200, listDto('l1', 'Rainy day')),
          'DELETE /api/lists/l1': (_) {
            there = false;
            return noContent();
          },
        }),
        at: '/profile',
      );
      await tapId(tester, 'M-PROFILE-02.list-l1');
      await tapId(tester, 'M-LISTS-04.delete');
      await tapId(tester, 'M-LISTS-04.delete-dialog.confirm');
      expect(byId('M-PROFILE-02'), findsOneWidget);
      expect(byId('M-PROFILE-02.list-l1'), findsNothing);
    });

    testWidgets('my lists read again after a list page (MCA-007)', (
      tester,
    ) async {
      final app = await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(),
          'GET /api/lists/l1': (_) => json(200, listDto('l1', 'Rainy day')),
        }),
        at: '/u/ece/lists',
      );
      final before = gets(app, '/api/profiles/ece/lists');
      await tapId(tester, 'M-LISTS-02.list-l1');
      await back(tester);
      expect(gets(app, '/api/profiles/ece/lists'), before + 1);
    });

    testWidgets('the watchlist follows the film page (MCA-008)', (
      tester,
    ) async {
      var films = [arrival, aftersun];
      await signedIn(
        tester,
        safetyApi(
          cinemaRoutes(watchlist: (_) => json(200, watchlistPage(films))),
        ),
        at: '/watchlist',
      );
      await tapId(tester, 'M-DIARY-05.film-329865');
      expect(byId('M-DIARY-05'), findsNothing);
      films = [aftersun];
      await back(tester);
      expect(byId('M-DIARY-05.film-329865'), findsNothing);
      expect(byId('M-DIARY-05.film-965150'), findsOneWidget);
    });

    testWidgets('the Profile tab follows what happened on another tab '
        '(MCA-008)', (tester) async {
      var films = [arrival];
      final app = await signedIn(
        tester,
        safetyApi(
          cinemaRoutes(watchlist: (_) => json(200, watchlistPage(films))),
        ),
        at: '/profile',
      );
      await app.go(tester, '/home');
      films = [arrival, aftersun];
      await app.go(tester, '/profile');
      expect(byId('M-PROFILE-02.watchlist-965150'), findsOneWidget);
    });

    testWidgets('the list of someone I blocked in their cinema is gone '
        '(MCA-001)', (tester) async {
      var blocked = false;
      Answer unless(Map<String, Object?> body) =>
          (_) => blocked ? apiError(404, 'not_found') : json(200, body);
      await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(
            username: 'deniz',
            lobbyJson: lobby(username: 'deniz', id: denizId),
          ),
          ...cinemaRoutes(),
          'GET /api/lists/l1': unless(
            listDto('l1', 'Deniz picks', username: 'deniz'),
          ),
          'PUT /api/users/me/blocks/$denizId': (_) {
            blocked = true;
            return noContent();
          },
        }),
        at: '/lists/l1',
      );
      await tapId(tester, 'M-LISTS-04.owner');
      await tapId(tester, 'M-PROFILE-01.more');
      await tester.tap(byId('M-PROFILE-01.more.block'));
      await tester.pumpAndSettle();
      await tapId(tester, 'M-SAFETY-01.block');
      expect(blocked, isTrue);
      expect(byId('M-LISTS-04'), findsOneWidget);
      expect(findText('Deniz picks'), findsNothing);
    });
  });

  group('older pages stay loaded (MCA-035)', () {
    testWidgets('after an entry', (tester) async {
      phone(tester, size: const Size(800, 1200));
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/ece/diary': (request) =>
              request.queryParameters['page'] == 2
              ? json(200, {
                  ...diaryPage([
                    entry('e2', aftersun, watchedOn: '2026-10-02'),
                  ]),
                  'page': 2,
                  'total': 2,
                })
              : json(200, {
                  ...diaryPage([entry('e1', arrival)]),
                  'has_more': true,
                  'total': 2,
                }),
          'GET /api/diary/e2': (_) => json(200, {
            'username': 'ece',
            'entry': entry('e2', aftersun, watchedOn: '2026-10-02'),
          }),
        }),
        at: '/diary',
      );
      await tapId(tester, 'M-DIARY-04.load-more');
      await tester.tap(find.text('Aftersun 2022', findRichText: true));
      await tester.pumpAndSettle();
      expect(byId('M-DIARY-04'), findsNothing);
      await back(tester);
      expect(byId('M-DIARY-04.entry-e2.more'), findsOneWidget);
      expect(byId('M-DIARY-04.entry-e1.more'), findsOneWidget);
    });
  });

  group('a quick second choice wins (MCA-012)', () {
    testWidgets('diary months', (tester) async {
      phone(tester, size: const Size(800, 1200));
      final november = Completer<ResponseBody>();
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/ece/diary': (request) =>
              switch (request.queryParameters['month']) {
                11 => november.future,
                10 => json(
                  200,
                  diaryPage([entry('oct', aftersun, watchedOn: '2026-10-02')]),
                ),
                _ => json(200, diaryPage([entry('e1', arrival)])),
              },
        }),
        at: '/diary',
      );
      await tester.tap(byId('M-DIARY-04.month-2026-11'));
      await tester.pump();
      await tester.tap(byId('M-DIARY-04.month-2026-10'));
      await tester.pumpAndSettle();
      november.complete(json(200, diaryPage([entry('nov', arrival)])));
      await tester.pumpAndSettle();
      expect(byId('M-DIARY-04.entry-oct.more'), findsOneWidget);
      expect(byId('M-DIARY-04.entry-nov.more'), findsNothing);
    });
  });

  group('a failed refresh keeps what is shown (MCA-016)', () {
    testWidgets('my cinema', (tester) async {
      var down = false;
      final routes = cinemaRoutes();
      final app = await signedIn(
        tester,
        (request) => down ? offline(request) : safetyApi(routes)(request),
        at: '/profile',
      );
      down = true;
      final before = app.adapter.requests.length;
      await tester.fling(find.text('@ece'), const Offset(0, 500), 1200);
      await tester.pumpAndSettle();
      expect(app.adapter.requests.length, greaterThan(before));
      expect(byId('M-PROFILE-02.error-state'), findsNothing);
      expect(find.text('@ece'), findsOneWidget);
      expect(byId('M-PROFILE-02.watchlist-329865'), findsOneWidget);
    });

    testWidgets('the watchlist, and pull to refresh says why', (tester) async {
      phone(tester);
      var down = false;
      await signedIn(
        tester,
        safetyApi(
          cinemaRoutes(
            watchlist: (_) => down
                ? apiError(500, 'internal', 'Something went wrong.')
                : json(200, watchlistPage([arrival])),
          ),
        ),
        at: '/watchlist',
      );
      down = true;
      await tester.fling(
        byId('M-DIARY-05.film-329865'),
        const Offset(0, 500),
        1200,
      );
      await tester.pumpAndSettle();
      expect(byId('M-DIARY-05.film-329865'), findsOneWidget);
      expect(find.byType(SnackBar), findsOneWidget);
    });
  });

  testWidgets(
    'the diary loads by itself when the connection is back (MCA-025)',
    (tester) async {
      var down = true;
      final monitor = ConnectionMonitor();
      addTearDown(monitor.dispose);
      final app = await TestApp.pump(
        tester,
        handler: (request) => down
            ? offline(request)
            : safetyApi({
                'GET /api/profiles/ece/diary': (_) =>
                    json(200, diaryPage([entry('e1', arrival)])),
              })(request),
        stored: storedTokens,
        connection: monitor,
      );
      await app.go(tester, '/diary');
      expect(byId('M-DIARY-04.entry-e1.more'), findsNothing);
      down = false;
      monitor.reportOnline();
      await tester.pumpAndSettle();
      expect(byId('M-DIARY-04.entry-e1.more'), findsOneWidget);
      await tester.pump(const Duration(seconds: 10));
    },
  );

  group('the watchlist', () {
    testWidgets('by title is sorted over every page (MCA-037)', (tester) async {
      phone(tester);
      await signedIn(
        tester,
        safetyApi(
          cinemaRoutes(
            watchlist: (request) => json(200, {
              ...watchlistPage(
                request.queryParameters['page'] == 2 ? [aftersun] : [inception],
              ),
              'has_more': request.queryParameters['page'] != 2,
              'total': 2,
            }),
          ),
        ),
        at: '/watchlist',
      );
      expect(byId('M-DIARY-05.film-965150'), findsNothing);
      await tapId(tester, 'M-DIARY-05.sort');
      await tapId(tester, 'M-DIARY-05.sort-sheet.title');
      expect(
        tester.getTopLeft(byId('M-DIARY-05.film-965150')).dx,
        lessThan(tester.getTopLeft(byId('M-DIARY-05.film-27205')).dx),
      );
    });

    testWidgets('a failed Undo says so (MCA-038)', (tester) async {
      phone(tester);
      await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(),
          'DELETE /api/watchlist/329865': (_) => noContent(),
          'PUT /api/watchlist/329865': (_) =>
              apiError(500, 'internal', 'Something went wrong.'),
        }),
        at: '/watchlist',
      );
      await tapId(tester, 'M-DIARY-05.film-329865.menu');
      await tapId(tester, 'M-DIARY-05.film-329865.remove');
      await tester.tap(find.text('Undo'));
      await tester.pumpAndSettle();
      expect(find.text('Something went wrong.'), findsOneWidget);
    });
  });

  testWidgets('no bookmarks while my watchlist is unknown (MCA-038)', (
    tester,
  ) async {
    await signedIn(
      tester,
      safetyApi({
        'GET /api/lists/l1': (_) =>
            json(200, listDto('l1', 'Deniz picks', username: 'deniz')),
        'GET /api/profiles/ece/watchlist': (_) => apiError(500, 'internal'),
      }),
      at: '/lists/l1',
    );
    expect(byId('M-LISTS-04.film-157336'), findsOneWidget);
    expect(byId('M-LISTS-04.film-157336.bookmark'), findsNothing);
  });

  group("someone else's cinema", () {
    Map<String, Answer> deniz({Answer? watchlist, Answer? relation}) => {
      ...cinemaRoutes(
        username: 'deniz',
        lobbyJson: lobby(username: 'deniz', id: denizId),
        watchlist: watchlist,
      ),
      'GET /api/matches/relation/$denizId':
          relation ?? (_) => json(200, {'relation': 'none'}),
    };

    testWidgets('an empty watchlist has no tab (MCA-040)', (tester) async {
      await signedIn(
        tester,
        safetyApi(deniz(watchlist: (_) => json(200, watchlistPage([])))),
        at: '/u/deniz',
      );
      expect(byId('M-PROFILE-01.tab-watched'), findsOneWidget);
      expect(byId('M-PROFILE-01.tab-watchlist'), findsNothing);
    });

    testWidgets('a relation that cannot be read says so and can be tried again '
        '(MCA-041)', (tester) async {
      var down = true;
      await signedIn(
        tester,
        safetyApi({
          ...deniz(),
          'GET /api/matches/twins/$denizId': (request) =>
              down ? offline(request) : json(200, twin()),
          'GET /api/matches/relation/$denizId': (request) =>
              down ? offline(request) : json(200, {'relation': 'none'}),
        }),
        at: '/u/deniz',
      );
      expect(byId('C-RELATION-BUTTON.send'), findsNothing);
      down = false;
      await tapId(tester, 'M-PROFILE-01.relation-error.retry');
      expect(byId('C-RELATION-BUTTON.send'), findsOneWidget);
    });
  });
}
