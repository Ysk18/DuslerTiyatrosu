import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/moderation/models/content_kind.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/safety/report_sheet.dart';

import '../../support/app.dart';
import '../../support/safety.dart';

const _id = ScreenIds.reportSheet;
const _reports = '/api/reports';
const _mertId = '0193a5d2-0000-7000-8000-00000000000a';
const _reviewId = '0193a5d2-0000-7000-8000-0000000000a1';

final _review = ReportTarget.review(
  id: _reviewId,
  subtitle: 'Review by @mertkareler on Past Lives',
  author: (id: _mertId, username: 'mertkareler'),
);

Future<ReportResult?> Function() _open(
  WidgetTester tester, [
  ReportTarget? target,
]) {
  ReportResult? result;
  showReportSheet(
    screenContext(tester),
    target ?? _review,
  ).then((value) => result = value);
  return () async => result;
}

Future<void> _chooseSpoiler(WidgetTester tester) =>
    tapId(tester, '$_id.reason.spoiler');

void main() {
  group('M-SAFETY-02 Report sheet', () {
    test('one sheet for every target; only the title changes', () {
      const author = (id: _mertId, username: 'mertkareler');
      expect(
        ReportTarget.user(id: _mertId, username: 'mertkareler').title,
        'Report @mertkareler',
      );
      expect(ReportTarget.review(id: 'r').title, 'Report review');
      expect(ReportTarget.list(id: 'l').title, 'Report list');
      expect(ReportTarget.message(id: 'm').title, 'Report message');
      expect(ReportTarget.room(id: 'r').title, 'Report room');
      expect(ReportTarget.movieNight(id: 'n').title, 'Report Movie Night');
      expect(ReportTarget.filmEvent(id: 'e').title, 'Report Film Event');
      expect(ReportTarget.movieNight(id: 'n').kind, ContentKind.movieNight);
      // "Also block" only for what a user wrote (the design's note on B5).
      expect(ReportTarget.review(id: 'r', author: author).canAlsoBlock, isTrue);
      expect(
        ReportTarget.message(id: 'm', author: author).canAlsoBlock,
        isTrue,
      );
      expect(ReportTarget.list(id: 'l', author: author).canAlsoBlock, isTrue);
      expect(
        ReportTarget.user(id: _mertId, username: 'mertkareler').canAlsoBlock,
        isTrue,
      );
      expect(ReportTarget.review(id: 'r').canAlsoBlock, isFalse);
      expect(ReportTarget.room(id: 'r').canAlsoBlock, isFalse);
      expect(ReportTarget.filmEvent(id: 'e').canAlsoBlock, isFalse);
    });

    testWidgets('no reason yet: Send stays disabled (.no-reason-yet)', (
      tester,
    ) async {
      await signedIn(tester, safetyApi());
      _open(tester);
      await tester.pumpAndSettle();

      expect(byId(_id), findsOneWidget);
      expect(find.text('Report review'), findsOneWidget);
      expect(find.text('Review by @mertkareler on Past Lives'), findsOneWidget);
      for (final reason in [
        'Spam',
        'Harassment',
        'Hate speech',
        'Sexual content',
        'Spoiler',
        'Other',
      ]) {
        expect(find.text(reason), findsOneWidget);
      }
      expect(find.text('Choose a reason to send.'), findsOneWidget);
      expect(find.text('0 / 500'), findsOneWidget);
      final send = tester.widget<FilledButton>(
        find.descendant(
          of: byId('$_id.send'),
          matching: find.byType(FilledButton),
        ),
      );
      expect(send.onPressed, isNull);
    });

    testWidgets('reason and note are sent, then thanks (.thanks)', (
      tester,
    ) async {
      final app = await signedIn(
        tester,
        safetyApi({'POST $_reports': (_) => noContent()}),
      );
      final result = _open(tester);
      await tester.pumpAndSettle();
      await _chooseSpoiler(tester);
      expect(find.text('Choose a reason to send.'), findsNothing);
      await tester.enterText(
        byId('$_id.comment'),
        'Reveals the ending in the first line, no spoiler tag.',
      );
      await tester.pump();
      expect(find.text('53 / 500'), findsOneWidget);
      await tapId(tester, '$_id.send');

      expect(sent(app, 'POST', _reports).map(TestApp.body), [
        {
          'comment': 'Reveals the ending in the first line, no spoiler tag.',
          'reason': 'spoiler',
          'target': {'id': _reviewId, 'kind': 'review'},
        },
      ]);
      expect(byId('$_id.thanks'), findsOneWidget);
      expect(find.text('Thanks for reporting'), findsOneWidget);
      expect(
        find.text("Moderators will review it. They won't know it was you."),
        findsOneWidget,
      );
      expect(find.text('Also block @mertkareler'), findsOneWidget);

      await tapId(tester, '$_id.done');
      expect(byId(_id), findsNothing);
      expect(await result(), ReportResult.sent);
    });

    testWidgets('a blank note is left out', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi({'POST $_reports': (_) => noContent()}),
      );
      _open(tester);
      await tester.pumpAndSettle();
      await _chooseSpoiler(tester);
      await tester.enterText(byId('$_id.comment'), '   ');
      await tapId(tester, '$_id.send');

      expect(TestApp.body(sent(app, 'POST', _reports).single), {
        'reason': 'spoiler',
        'target': {'id': _reviewId, 'kind': 'review'},
      });
    });

    testWidgets('the note stops at 500 characters', (tester) async {
      await signedIn(tester, safetyApi());
      _open(tester);
      await tester.pumpAndSettle();
      await tester.enterText(byId('$_id.comment'), 'x' * 600);
      await tester.pump();
      expect(find.text('500 / 500'), findsOneWidget);
    });

    testWidgets('reasons and note lock while sending (.sending)', (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi({
          'POST $_reports': (_) async {
            await Future<void>.delayed(const Duration(seconds: 1));
            return noContent();
          },
        }),
      );
      _open(tester);
      await tester.pumpAndSettle();
      await _chooseSpoiler(tester);
      await tester.tap(byId('$_id.send'));
      await tester.pump();

      expect(find.text('Sending'), findsOneWidget);
      final field = tester.widget<TextField>(
        find.descendant(
          of: byId('$_id.comment'),
          matching: find.byType(TextField),
        ),
      );
      expect(field.enabled, isFalse);
      final other = tester.widget<RadioListTile<Object>>(
        find.descendant(
          of: byId('$_id.reason.other'),
          matching: find.byWidgetPredicate((w) => w is RadioListTile),
        ),
      );
      expect(other.enabled, isFalse);

      await tester.pumpAndSettle(const Duration(seconds: 1));
      expect(byId('$_id.thanks'), findsOneWidget);
    });

    testWidgets('a swipe cannot lose a report on its way (review #2)', (
      tester,
    ) async {
      final answer = Completer<void>();
      await signedIn(
        tester,
        safetyApi({
          'POST $_reports': (_) async {
            await answer.future;
            return noContent();
          },
        }),
      );
      _open(tester);
      await tester.pumpAndSettle();
      await _chooseSpoiler(tester);
      await tester.tap(byId('$_id.send'));
      await tester.pump();
      await tester.drag(byId(_id), const Offset(0, 600));
      await tester.pump(const Duration(milliseconds: 500));
      expect(byId(_id), findsOneWidget);

      answer.complete();
      await tester.pumpAndSettle();
      expect(byId('$_id.thanks'), findsOneWidget);
    });

    testWidgets('Also block opens the block sheet (M-SAFETY-01)', (
      tester,
    ) async {
      final app = await signedIn(
        tester,
        safetyApi({
          'POST $_reports': (_) => noContent(),
          'PUT /api/users/me/blocks/$_mertId': (_) => noContent(),
        }),
      );
      final result = _open(tester);
      await tester.pumpAndSettle();
      await _chooseSpoiler(tester);
      await tapId(tester, '$_id.send');
      await tapId(tester, '$_id.also-block');

      expect(byId(_id), findsNothing);
      expect(byId(ScreenIds.blockSheet), findsOneWidget);
      await tapId(tester, '${ScreenIds.blockSheet}.block');
      expect(sent(app, 'PUT', '/api/users/me/blocks/$_mertId'), hasLength(1));
      expect(find.text('@mertkareler is blocked'), findsOneWidget);
      expect(await result(), ReportResult.sentAndBlocked);
    });

    testWidgets('no Also block for a room', (tester) async {
      await signedIn(tester, safetyApi({'POST $_reports': (_) => noContent()}));
      _open(
        tester,
        ReportTarget.room(id: 'room-1', subtitle: 'Slow Cinema Club'),
      );
      await tester.pumpAndSettle();
      expect(find.text('Report room'), findsOneWidget);
      await _chooseSpoiler(tester);
      await tapId(tester, '$_id.send');
      expect(byId('$_id.thanks'), findsOneWidget);
      expect(byId('$_id.also-block'), findsNothing);
    });

    testWidgets('content that is gone (.report-content-no-longer-available)', (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi({'POST $_reports': (_) => apiError(404, 'not_found')}),
      );
      final result = _open(tester);
      await tester.pumpAndSettle();
      await _chooseSpoiler(tester);
      await tapId(tester, '$_id.send');

      expect(byId('$_id.report-content-no-longer-available'), findsOneWidget);
      expect(find.text('This content is no longer available'), findsOneWidget);
      expect(
        find.text(
          "It may have been removed already, so there's nothing left to report.",
        ),
        findsOneWidget,
      );
      expect(find.textContaining('block'), findsNothing);
      await tapId(tester, '$_id.close');
      expect(byId(_id), findsNothing);
      expect(await result(), ReportResult.notFound);
    });

    testWidgets('429 counts down on Send', (tester) async {
      await signedIn(
        tester,
        safetyApi({'POST $_reports': (_) => rateLimited(75)}),
      );
      _open(tester);
      await tester.pumpAndSettle();
      await _chooseSpoiler(tester);
      await tapId(tester, '$_id.send');
      expect(find.text('Try again in 1:15'), findsOneWidget);
    });

    testWidgets('a refused note shows the API message (422)', (tester) async {
      await signedIn(
        tester,
        safetyApi({
          'POST $_reports': (_) => apiError(
            422,
            'validation',
            'the comment contains an insecure link',
          ),
        }),
      );
      _open(tester);
      await tester.pumpAndSettle();
      await _chooseSpoiler(tester);
      await tapId(tester, '$_id.send');
      expect(byId(_id), findsOneWidget);
      expect(
        find.text('The comment contains an insecure link.'),
        findsOneWidget,
      );
    });

    testWidgets('no network: "Couldn\'t send. Try again."', (tester) async {
      await signedIn(tester, safetyApi({'POST $_reports': offline}));
      _open(tester);
      await tester.pumpAndSettle();
      await _chooseSpoiler(tester);
      await tapId(tester, '$_id.send');
      expect(find.text("Couldn't send. Try again."), findsOneWidget);
      expect(find.text('Send report'), findsOneWidget);
    });
  });
}
