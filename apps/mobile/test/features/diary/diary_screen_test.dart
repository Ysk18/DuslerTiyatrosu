import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/diary/diary_screen.dart';

import '../../core/api/fake_http.dart';
import 'fake_diary_api.dart';

const _id = ScreenIds.diary;
const _entryId = ScreenIds.diaryEntry;
const _reviewId = ScreenIds.reviewEditor;
final _today = DateTime(2026, 12, 2, 10);

Map<String, FakeRoute> _routes(FakeRoute diary, {String user = 'ada'}) => {
  'GET /api/auth/me': (request) => me(user),
  'GET /api/profiles/ada/diary': diary,
};

final _two = diaryPage([
  entry(
    'e1',
    watchedOn: '2026-12-01',
    rating: 4.5,
    rewatch: true,
    review: 'Red pill, every time.',
  ),
  entry(
    'e2',
    filmId: 155,
    title: 'The Dark Knight',
    year: 2008,
    watchedOn: '2026-11-20',
    review: 'The ferry scene!',
    spoiler: true,
  ),
]);

Future<void> _pumpDiary(
  WidgetTester tester,
  FakeDiaryApi api, {
  String? username,
  double textScale = 1,
}) => api.pump(
  tester,
  DiaryScreen(username: username, today: () => _today),
  textScale: textScale,
);

Map<String, dynamic> _queryOf(FakeDiaryApi api, String call) =>
    api.queries[api.calls.lastIndexOf(call)];

Future<void> _tapEntryAction(
  WidgetTester tester,
  String entryId,
  String action,
) async {
  final button = byId('$_id.entry-$entryId.$action');
  await tester.ensureVisible(button);
  await tester.tap(button);
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('shows the own diary by month, newest first', (tester) async {
    final api = FakeDiaryApi(_routes((request) => _two));
    await _pumpDiary(tester, api);

    expect(byId(_id), findsOneWidget);
    expect(_queryOf(api, 'GET /api/profiles/ada/diary'), {'page': 1});
    expect(find.text('December 2026'), findsOneWidget);
    expect(find.text('November 2026'), findsOneWidget);
    expect(find.text('The Matrix · 1999'), findsOneWidget);
    expect(find.text('1 Dec 2026'), findsOneWidget);
    expect(find.text('★★★★½'), findsOneWidget);
    expect(find.text('Rewatch'), findsOneWidget);
    expect(byId('$_id.entry-e1.rewatch'), findsOneWidget);
    expect(byId('$_id.entry-e2.rewatch'), findsNothing);
    expect(find.text('Red pill, every time.'), findsOneWidget);
    expect(byId('$_id.entry-e1.text'), findsOneWidget);
    expect(byId('$_id.log'), findsOneWidget);
    expect(byId('$_id.entry-e1.edit'), findsOneWidget);
  });

  testWidgets('a spoiler review stays veiled for a visitor until shown', (
    tester,
  ) async {
    final api = FakeDiaryApi(_routes((request) => _two, user: 'cem'));
    await _pumpDiary(tester, api, username: 'ada');

    expect(find.text('The ferry scene!'), findsNothing);
    expect(byId('$_id.entry-e2.text'), findsNothing);
    expect(find.text('Contains spoilers'), findsOneWidget);
    await _tapEntryAction(tester, 'e2', 'show-spoiler');
    expect(find.text('The ferry scene!'), findsOneWidget);
    expect(byId('$_id.entry-e2.text'), findsOneWidget);
  });

  testWidgets('a first diary invites the first log', (tester) async {
    final api = FakeDiaryApi(_routes((request) => diaryPage([])));
    await _pumpDiary(tester, api);

    expect(find.text('No diary entries yet'), findsOneWidget);
    expect(find.text('Log a film and it shows up here.'), findsOneWidget);
  });

  testWidgets('filters by month and says when a month has no entries', (
    tester,
  ) async {
    final api = FakeDiaryApi(
      _routes(
        (request) =>
            request.queryParameters['month'] == 11 ? diaryPage([]) : _two,
      ),
    );
    await _pumpDiary(tester, api);

    await tester.tap(byId('$_id.month'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_id.month-2026-11'));
    await tester.pumpAndSettle();

    expect(_queryOf(api, 'GET /api/profiles/ada/diary'), {
      'year': 2026,
      'month': 11,
      'page': 1,
    });
    expect(find.text('No entries in November 2026'), findsOneWidget);

    await tester.tap(byId('$_id.month'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_id.month-all'));
    await tester.pumpAndSettle();
    expect(_queryOf(api, 'GET /api/profiles/ada/diary'), {'page': 1});
    expect(find.text('The Matrix · 1999'), findsOneWidget);
  });

  testWidgets('filters by a whole year (FR-08.5)', (tester) async {
    final api = FakeDiaryApi(
      _routes(
        (request) =>
            request.queryParameters['year'] == 2025 ? diaryPage([]) : _two,
      ),
    );
    await _pumpDiary(tester, api);

    await tester.tap(byId('$_id.month'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_id.year-2026'));
    await tester.pumpAndSettle();

    expect(_queryOf(api, 'GET /api/profiles/ada/diary'), {
      'year': 2026,
      'page': 1,
    });
    expect(find.text('All of 2026'), findsOneWidget);
    expect(find.text('The Matrix · 1999'), findsOneWidget);

    // Last year comes before its December.
    await tester.tap(byId('$_id.month'));
    await tester.pumpAndSettle();
    await tester.scrollUntilVisible(
      byId('$_id.year-2025'),
      200,
      scrollable: find.byType(Scrollable).last,
    );
    await tester.tap(byId('$_id.year-2025'));
    await tester.pumpAndSettle();

    expect(_queryOf(api, 'GET /api/profiles/ada/diary'), {
      'year': 2025,
      'page': 1,
    });
    expect(find.text('No entries in 2025'), findsOneWidget);
  });

  testWidgets('loads the next page on Load more', (tester) async {
    final api = FakeDiaryApi(
      _routes(
        (request) => request.queryParameters['page'] == 2
            ? diaryPage([
                entry(
                  'e9',
                  title: 'Alien',
                  year: 1979,
                  watchedOn: '2025-05-01',
                ),
              ], page: 2)
            : diaryPage([entry('e1')], hasMore: true),
      ),
    );
    await _pumpDiary(tester, api);

    await tester.tap(byId('$_id.load-more'));
    await tester.pumpAndSettle();

    expect(_queryOf(api, 'GET /api/profiles/ada/diary'), {'page': 2});
    expect(find.text('The Matrix · 1999'), findsOneWidget);
    expect(find.text('Alien · 1979'), findsOneWidget);
    expect(find.text('May 2025'), findsOneWidget);
    expect(byId('$_id.load-more'), findsNothing);
  });

  testWidgets('offers Try again when the diary does not load', (tester) async {
    var fail = true;
    final api = FakeDiaryApi(
      _routes((request) => fail ? apiError(500, 'internal', 'Boom.') : _two),
    );
    await _pumpDiary(tester, api);

    expect(
      find.text("Couldn't load this. Check your connection."),
      findsOneWidget,
    );
    fail = false;
    await tester.tap(byId('$_id.retry'));
    await tester.pumpAndSettle();
    expect(find.text('The Matrix · 1999'), findsOneWidget);
  });

  testWidgets('a visitor sees no owner buttons', (tester) async {
    final api = FakeDiaryApi(_routes((request) => _two, user: 'deniz'));
    await _pumpDiary(tester, api, username: 'ada');

    expect(find.text('The Matrix · 1999'), findsOneWidget);
    expect(byId('$_id.entry-e1.edit'), findsNothing);
    expect(byId('$_id.entry-e1.delete'), findsNothing);
    expect(byId('$_id.entry-e1.review'), findsNothing);
    expect(byId('$_id.log'), findsNothing);
  });

  testWidgets('a hidden diary looks like a private one', (tester) async {
    final api = FakeDiaryApi({'GET /api/auth/me': (request) => me('deniz')});
    await _pumpDiary(tester, api, username: 'ada');

    expect(find.text('ada keeps this section private.'), findsOneWidget);
  });

  testWidgets('deletes an entry after asking', (tester) async {
    var deleted = false;
    final api = FakeDiaryApi({
      ..._routes((request) => deleted ? diaryPage([entry('e1')]) : _two),
      'DELETE /api/diary/e2': (request) {
        deleted = true;
        return null;
      },
    });
    await _pumpDiary(tester, api);

    await _tapEntryAction(tester, 'e2', 'delete');
    expect(find.text('Delete this entry?'), findsOneWidget);
    expect(
      find.text(
        'The Dark Knight, watched 20 Nov 2026, and its review will be removed '
        'from your diary. Your rating for the film stays.',
      ),
      findsOneWidget,
    );
    await tester.tap(byId('$_id.delete-dialog.confirm'));
    await tester.pumpAndSettle();

    expect(api.calls, contains('DELETE /api/diary/e2'));
    expect(find.text('Entry deleted'), findsOneWidget);
    expect(find.text('The Dark Knight · 2008'), findsNothing);
  });

  testWidgets('Cancel keeps the entry', (tester) async {
    final api = FakeDiaryApi(_routes((request) => _two));
    await _pumpDiary(tester, api);

    await _tapEntryAction(tester, 'e2', 'delete');
    await tester.tap(byId('$_id.delete-dialog.cancel'));
    await tester.pumpAndSettle();

    expect(api.calls, isNot(contains('DELETE /api/diary/e2')));
  });

  testWidgets('edits the date, rating and rewatch mark of an entry', (
    tester,
  ) async {
    final api = FakeDiaryApi({
      ..._routes((request) => _two),
      'PUT /api/diary/e1': (request) => null,
    });
    await _pumpDiary(tester, api);

    await _tapEntryAction(tester, 'e1', 'edit');
    expect(byId(_entryId), findsOneWidget);
    expect(find.text('1 Dec 2026'), findsOneWidget);

    await tester.tap(byId('$_entryId.rating.stars-2'));
    await tester.tap(byId('$_entryId.rewatch'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_entryId.save'));
    await tester.pumpAndSettle();

    expect(jsonDecode(api.bodies['PUT /api/diary/e1']! as String), {
      'watched_on': '2026-12-01',
      'rating': 2,
      'rewatch': false,
    });
    expect(byId(_entryId), findsNothing);
    expect(find.text('Saved'), findsOneWidget);
    expect(
      api.calls.where((call) => call == 'GET /api/profiles/ada/diary'),
      hasLength(2),
    );
  });

  testWidgets('a failed edit keeps the changes', (tester) async {
    final api = FakeDiaryApi({
      ..._routes((request) => _two),
      'PUT /api/diary/e1': (request) => apiError(500, 'internal', 'Boom.'),
    });
    await _pumpDiary(tester, api);

    await _tapEntryAction(tester, 'e1', 'edit');
    await tester.tap(byId('$_entryId.rating.stars-2'));
    await tester.tap(byId('$_entryId.save'));
    await tester.pumpAndSettle();

    expect(
      find.text("Couldn't save. Your changes are still here. Try again."),
      findsOneWidget,
    );
    expect(byId(_entryId), findsOneWidget);
  });

  group('review editor', () {
    testWidgets('writes a review with a spoiler mark', (tester) async {
      final api = FakeDiaryApi({
        ..._routes((request) => diaryPage([entry('e1')])),
        'PUT /api/diary/e1/review': (request) => null,
      });
      await _pumpDiary(tester, api);

      await _tapEntryAction(tester, 'e1', 'review');
      expect(byId(_reviewId), findsOneWidget);
      expect(find.text('Review of The Matrix'), findsOneWidget);
      await tester.enterText(byId('$_reviewId.text'), 'Whoa.');
      await tester.tap(byId('$_reviewId.spoiler'));
      await tester.pumpAndSettle();
      expect(find.text('5 / 5000'), findsOneWidget);
      await tester.tap(byId('$_reviewId.save'));
      await tester.pumpAndSettle();

      expect(jsonDecode(api.bodies['PUT /api/diary/e1/review']! as String), {
        'text': 'Whoa.',
        'spoiler': true,
      });
      expect(find.text('Review saved'), findsOneWidget);
    });

    testWidgets('keeps the text when the review is refused', (tester) async {
      final api = FakeDiaryApi({
        ..._routes((request) => diaryPage([entry('e1', review: 'Old.')])),
        'PUT /api/diary/e1/review': (request) =>
            apiError(422, 'validation', 'It contains a link to a blocked site'),
      });
      await _pumpDiary(tester, api);

      await _tapEntryAction(tester, 'e1', 'review');
      expect(find.text('Old.'), findsWidgets);
      await tester.enterText(byId('$_reviewId.text'), 'see bad.example');
      await tester.tap(byId('$_reviewId.save'));
      await tester.pumpAndSettle();

      expect(
        find.text(
          "This review can't be saved yet: It contains a link to a blocked "
          'site. Your text is still here.',
        ),
        findsOneWidget,
      );
      expect(find.text('see bad.example'), findsOneWidget);
    });

    testWidgets('deletes an existing review', (tester) async {
      final api = FakeDiaryApi({
        ..._routes((request) => diaryPage([entry('e1', review: 'Old.')])),
        'DELETE /api/diary/e1/review': (request) => null,
      });
      await _pumpDiary(tester, api);

      await _tapEntryAction(tester, 'e1', 'review');
      await tester.tap(byId('$_reviewId.delete'));
      await tester.pumpAndSettle();
      expect(find.text('Delete this review?'), findsOneWidget);
      expect(api.calls, isNot(contains('DELETE /api/diary/e1/review')));
      await tester.tap(byId('$_reviewId.delete-dialog.confirm'));
      await tester.pumpAndSettle();

      expect(api.calls, contains('DELETE /api/diary/e1/review'));
      expect(find.text('Review deleted'), findsOneWidget);
    });

    testWidgets('asks before discarding a changed review', (tester) async {
      final api = FakeDiaryApi(_routes((request) => diaryPage([entry('e1')])));
      await _pumpDiary(tester, api);

      await _tapEntryAction(tester, 'e1', 'review');
      await tester.enterText(byId('$_reviewId.text'), 'Half a thought');
      await tester.tap(byId('$_reviewId.close'));
      await tester.pumpAndSettle();

      expect(find.text('Discard this review?'), findsOneWidget);
      await tester.tap(byId('$_reviewId.discard-dialog.keep'));
      await tester.pumpAndSettle();
      expect(byId(_reviewId), findsOneWidget);

      await tester.tap(byId('$_reviewId.close'));
      await tester.pumpAndSettle();
      await tester.tap(byId('$_reviewId.discard-dialog.discard'));
      await tester.pumpAndSettle();
      expect(byId(_reviewId), findsNothing);
      expect(api.calls, isNot(contains('PUT /api/diary/e1/review')));
    });

    testWidgets('an unchanged review closes without asking', (tester) async {
      final api = FakeDiaryApi(_routes((request) => diaryPage([entry('e1')])));
      await _pumpDiary(tester, api);

      await _tapEntryAction(tester, 'e1', 'review');
      await tester.tap(byId('$_reviewId.close'));
      await tester.pumpAndSettle();
      expect(byId(_reviewId), findsNothing);
    });
  });

  testWidgets('fits a small phone with large text', (tester) async {
    final api = FakeDiaryApi(_routes((request) => _two));
    await _pumpDiary(tester, api, textScale: 1.3);
    expect(tester.takeException(), isNull);

    await _tapEntryAction(tester, 'e1', 'edit');
    expect(tester.takeException(), isNull);
  });

  testWidgets('UI-074: the author reads their own spoiler review unveiled', (
    tester,
  ) async {
    final api = FakeDiaryApi(_routes((request) => _two));
    await _pumpDiary(tester, api);

    expect(find.text('The ferry scene!'), findsOneWidget);
    expect(find.text('Contains spoilers'), findsNothing);
  });

  testWidgets('UI-184: system Back on a changed entry asks before leaving', (
    tester,
  ) async {
    final api = FakeDiaryApi(_routes((request) => _two));
    await _pumpDiary(tester, api);

    await _tapEntryAction(tester, 'e1', 'edit');
    await tester.tap(byId('$_entryId.rating.stars-2'));
    await tester.pumpAndSettle();
    await tester.binding.handlePopRoute();
    await tester.pumpAndSettle();

    expect(byId('$_entryId.discard-dialog'), findsOneWidget);
    expect(find.text('Leave without saving?'), findsOneWidget);
    expect(find.text('Your changes will be lost.'), findsOneWidget);
    await tester.tap(byId('$_entryId.discard-dialog.keep'));
    await tester.pumpAndSettle();
    expect(byId(_entryId), findsOneWidget);

    await tester.tap(byId('$_entryId.close'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_entryId.discard-dialog.discard'));
    await tester.pumpAndSettle();
    expect(byId(_entryId), findsNothing);
    expect(api.calls, isNot(contains('PUT /api/diary/e1')));
  });

  testWidgets('an unchanged entry closes on system Back without asking', (
    tester,
  ) async {
    final api = FakeDiaryApi(_routes((request) => _two));
    await _pumpDiary(tester, api);

    await _tapEntryAction(tester, 'e1', 'edit');
    await tester.binding.handlePopRoute();
    await tester.pumpAndSettle();

    expect(byId('$_entryId.discard-dialog'), findsNothing);
    expect(byId(_entryId), findsNothing);
  });

  testWidgets('UI-074: Cancel on "Delete this review?" keeps the review', (
    tester,
  ) async {
    final api = FakeDiaryApi(
      _routes((request) => diaryPage([entry('e1', review: 'Old.')])),
    );
    await _pumpDiary(tester, api);

    await _tapEntryAction(tester, 'e1', 'review');
    await tester.tap(byId('$_reviewId.delete'));
    await tester.pumpAndSettle();
    expect(
      find.text(
        'Your review of The Matrix will be removed. The diary entry and your '
        'rating stay.',
      ),
      findsOneWidget,
    );
    await tester.tap(byId('$_reviewId.delete-dialog.cancel'));
    await tester.pumpAndSettle();

    expect(byId(_reviewId), findsOneWidget);
    expect(api.calls, isNot(contains('DELETE /api/diary/e1/review')));
  });
}
