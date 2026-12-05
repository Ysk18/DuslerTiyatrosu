import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/safety/report_sheet.dart';
import 'package:solaris/features/safety/safety_menu.dart';

import '../../support/app.dart';

const _menu = 'M-FILM-01.review.more';
const _mertId = '0193a5d2-0000-7000-8000-00000000000a';
const _mert = (id: _mertId, username: 'mertkareler');

/// A teammate's screen with the ⋯ menu in its app bar, over a fake API.
Future<FakeAdapter> _pump(
  WidgetTester tester,
  ReportTarget target, {
  VoidCallback? onBlocked,
  List<SafetyMenuItem> items = const [],
  Handler? handler,
}) async {
  final adapter = FakeAdapter(handler ?? (_) => noContent());
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = adapter;
  await tester.pumpWidget(
    AppScope(
      session: SessionController(MemoryTokenStore()),
      api: SolarisApi(dio),
      child: MaterialApp(
        home: Scaffold(
          appBar: AppBar(
            actions: [
              SafetyMenuButton(
                id: _menu,
                target: target,
                items: items,
                onBlocked: onBlocked,
              ),
            ],
          ),
        ),
      ),
    ),
  );
  return adapter;
}

Future<void> _tap(WidgetTester tester, String id) async {
  await tester.tap(byId(id));
  await tester.pumpAndSettle();
}

void main() {
  group('SafetyMenuButton (FR-02.11)', () {
    testWidgets('a review: Report review and Block @author', (tester) async {
      await _pump(tester, ReportTarget.review(id: 'r1', author: _mert));
      await _tap(tester, _menu);
      expect(find.text('Report review'), findsOneWidget);
      expect(find.text('Block @mertkareler'), findsOneWidget);
      expect(byId('$_menu.report'), findsOneWidget);
      expect(byId('$_menu.block'), findsOneWidget);
    });

    testWidgets('a user: Report @name and Block @name', (tester) async {
      await _pump(
        tester,
        ReportTarget.user(id: _mertId, username: 'mertkareler'),
      );
      await _tap(tester, _menu);
      expect(find.text('Report @mertkareler'), findsOneWidget);
      expect(find.text('Block @mertkareler'), findsOneWidget);
    });

    testWidgets('rooms, Movie Nights and Film Events: report only', (
      tester,
    ) async {
      for (final target in [
        ReportTarget.room(id: 'room'),
        ReportTarget.movieNight(id: 'night'),
        ReportTarget.filmEvent(id: 'event'),
      ]) {
        await _pump(tester, target);
        await _tap(tester, _menu);
        expect(find.text(target.title), findsOneWidget);
        expect(byId('$_menu.block'), findsNothing);
        await tester.tapAt(Offset.zero);
        await tester.pumpAndSettle();
      }
    });

    testWidgets("the owner's own items come first", (tester) async {
      var shared = false;
      await _pump(
        tester,
        ReportTarget.filmEvent(id: 'event'),
        items: [
          SafetyMenuItem(
            id: '$_menu.share',
            icon: Icons.ios_share,
            label: 'Share event',
            onSelected: () => shared = true,
          ),
        ],
      );
      await _tap(tester, _menu);
      final share = tester.getTopLeft(find.text('Share event')).dy;
      final report = tester.getTopLeft(find.text('Report Film Event')).dy;
      expect(share, lessThan(report));
      await _tap(tester, '$_menu.share');
      expect(shared, isTrue);
    });

    testWidgets('Report opens the report sheet', (tester) async {
      await _pump(tester, ReportTarget.review(id: 'r1', author: _mert));
      await _tap(tester, _menu);
      await _tap(tester, '$_menu.report');
      expect(byId(ScreenIds.reportSheet), findsOneWidget);
    });

    testWidgets('Block opens the block sheet and tells the screen', (
      tester,
    ) async {
      var blocked = 0;
      final adapter = await _pump(
        tester,
        ReportTarget.review(id: 'r1', author: _mert),
        onBlocked: () => blocked++,
      );
      await _tap(tester, _menu);
      await _tap(tester, '$_menu.block');
      expect(byId(ScreenIds.blockSheet), findsOneWidget);
      await _tap(tester, '${ScreenIds.blockSheet}.block');

      expect(adapter.requests.single.path, '/api/users/me/blocks/$_mertId');
      expect(blocked, 1);
    });

    testWidgets('a report followed by Also block tells the screen too', (
      tester,
    ) async {
      var blocked = 0;
      await _pump(
        tester,
        ReportTarget.message(id: 'm1', author: _mert),
        onBlocked: () => blocked++,
      );
      await _tap(tester, _menu);
      await _tap(tester, '$_menu.report');
      await _tap(tester, '${ScreenIds.reportSheet}.reason.harassment');
      await _tap(tester, '${ScreenIds.reportSheet}.send');
      await _tap(tester, '${ScreenIds.reportSheet}.also-block');
      await _tap(tester, '${ScreenIds.blockSheet}.block');
      expect(blocked, 1);
    });
  });
}
