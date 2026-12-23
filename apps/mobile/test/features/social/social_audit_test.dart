import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/app/live_updates.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/features/social/notifications_screen.dart';

import '../../support/app.dart';
import 'fixtures.dart';

const _notices = ScreenIds.notifications;
const _twins = ScreenIds.twins;
const _form = ScreenIds.verifiedForm;
const _offlineText = "Couldn't reach Solaris. Check your connection.";

/// The UI audit's findings on notifications, film twins and the application form (MCB-013, 014,
/// 036 to 038, 044).
void main() {
  final row = notice(
    id: 'n-match',
    kind: 'match_requested',
    text: 'Match request from mert',
    actor: user(mert, 'mert'),
    targetId: mert,
  );

  Future<void> pull(WidgetTester tester) async {
    unawaited(
      tester
          .widget<RefreshIndicator>(find.byType(RefreshIndicator).last)
          .onRefresh(),
    );
    await tester.pumpAndSettle();
  }

  group('M-NOTIF-01', () {
    testWidgets('MCB-013 the error goes when the list has loaded', (
      tester,
    ) async {
      var up = false;
      await openSocial(
        tester,
        Paths.notifications,
        (_) => {
          'GET /api/notifications': (_) => up
              ? json(200, page([row], unread: 1))
              : apiError(500, 'internal'),
        },
      );
      expect(find.byType(ErrorState), findsOne);
      up = true;
      (tester.state(find.byType(NotificationsScreen)) as LiveUpdates)
          .onLiveResync();
      await tester.pumpAndSettle();
      expect(find.byType(ErrorState), findsNothing);
      expect(byId('$_notices.row.n-match'), findsOne);
    });

    testWidgets('MCB-036 a slow answer does not hold the target back, and two '
        'taps open it once', (tester) async {
      final slow = Completer<ResponseBody>();
      await openSocial(
        tester,
        Paths.notifications,
        (_) => {
          'GET /api/notifications': (_) => json(200, page([row], unread: 1)),
          'POST /api/notifications/n-match/read': (_) => slow.future,
          ...twinsAnswers(),
        },
      );
      final router = GoRouter.of(tester.element(find.byType(Scaffold).first));
      int pages() => router.routerDelegate.currentConfiguration.matches.length;
      final before = pages();
      await tester.tap(byId('$_notices.row.n-match'));
      await tester.tap(byId('$_notices.row.n-match'));
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pump(const Duration(milliseconds: 400));
      expect(byId(_twins), findsOne);
      expect(pages(), before + 1);
      slow.complete(noContent());
      await tester.pumpAndSettle();
      expect(pages(), before + 1);
    });

    testWidgets('MCB-038 a failed pull to refresh says so', (tester) async {
      var up = true;
      await openSocial(
        tester,
        Paths.notifications,
        (_) => {
          'GET /api/notifications': (RequestOptions request) =>
              up ? json(200, page([row], unread: 1)) : offline(request),
        },
      );
      up = false;
      await pull(tester);
      expect(find.text(_offlineText), findsOne);
      expect(byId('$_notices.row.n-match'), findsOne);
    });
  });

  group('M-TWINS-02', () {
    Map<String, Object?> few() => twinsAnswers(
      twins: {
        'status': 'too_few_ratings',
        'ratings_needed': 7,
        'twins': <Object>[],
      },
    );

    testWidgets('MCB-014 quick rate says when its films did not load', (
      tester,
    ) async {
      var up = false;
      await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...few(),
          'GET /api/recommendations/for-you': (_) =>
              up ? json(200, forYou()) : apiError(500, 'internal'),
        },
      );
      expect(byId('$_twins.films-error'), findsOne);
      up = true;
      await tapOn(tester, find.text('Try again'));
      expect(byId('$_twins.rate.496243'), findsOne);
    });

    testWidgets('MCB-037 a failed change keeps the saved rating', (
      tester,
    ) async {
      var up = true;
      await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...few(),
          'GET /api/recommendations/for-you': (_) => json(200, forYou()),
          'PUT /api/ratings/496243': (RequestOptions request) =>
              up ? noContent() : offline(request),
        },
      );
      await tapOn(tester, byId('$_twins.rate.496243'));
      await tapOn(tester, byId('$_twins.quick-rate.stars.star-4'));
      up = false;
      await tapOn(tester, byId('$_twins.quick-rate.stars.star-2'));
      final input = tester.widget<RatingInput>(find.byType(RatingInput));
      expect(input.value, 4);
      expect(findText('4 / 11 rated'), findsOne);
    });

    testWidgets('MCB-038 a failed pull to refresh says so', (tester) async {
      var up = true;
      Object? guarded(Object body) =>
          (RequestOptions request) => up ? json(200, body) : offline(request);
      await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          for (final entry in twinsAnswers().entries)
            entry.key: guarded(entry.value!),
        },
      );
      up = false;
      await pull(tester);
      expect(find.text(_offlineText), findsOne);
      expect(find.text('deniz'), findsWidgets);
    });
  });

  group('M-VERIFIED-03', () {
    testWidgets('MCB-044 Cancel and Back ask before typed answers go', (
      tester,
    ) async {
      await openSocial(
        tester,
        Paths.verified,
        (_) => {
          'GET /api/verification/me': (_) => json(200, {'application': null}),
        },
      );
      final router = GoRouter.of(tester.element(find.byType(Scaffold).first));
      unawaited(router.push(Paths.verifiedApply));
      await tester.pumpAndSettle();
      await tester.enterText(byId('$_form.description'), 'We run screenings');
      await tester.pumpAndSettle();
      await tapOn(tester, byId('$_form.cancel'));
      expect(findText('Leave without saving?'), findsOne);
      await tapOn(tester, byId('$_form.discard.keep-editing'));
      expect(find.text('We run screenings'), findsOne);
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      await tapOn(tester, byId('$_form.discard.leave'));
      expect(byId(_form), findsNothing);
    });
  });
}
