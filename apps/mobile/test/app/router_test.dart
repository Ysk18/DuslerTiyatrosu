import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/app/app.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/router.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/api/generated/users/models/privacy_settings.dart';
import 'package:solaris/features/identity/check_inbox_screen.dart';
import 'package:solaris/features/identity/privacy_preview_screen.dart';
import 'package:solaris/features/identity/privacy_rules.dart';

import '../support/accounts.dart';
import '../support/app.dart';

/// Every API call answers 404, except the account (the screens have their own tests).
Handler _api([Map<String, Object?>? unread]) => (request) {
  if (request.path == '/api/auth/me') return json(200, meJson());
  if (request.path == '/api/notifications/unread' && unread != null) {
    return json(200, unread);
  }
  return apiError(404, 'not_found');
};

Future<TestApp> _signedIn(
  WidgetTester tester, {
  Map<String, Object?>? unread,
}) => TestApp.pump(
  tester,
  handler: _api(unread),
  stored: storedTokens,
  notifications: unread != null,
);

Future<TestApp> _signedOut(WidgetTester tester) =>
    TestApp.pump(tester, handler: _api());

/// Records `SystemNavigator.pop`, the call that leaves the app.
List<String> _recordAppExits(WidgetTester tester) {
  final exits = <String>[];
  tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
    SystemChannels.platform,
    (call) async {
      if (call.method == 'SystemNavigator.pop') exits.add(call.method);
      return null;
    },
  );
  addTearDown(
    () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      null,
    ),
  );
  return exits;
}

/// A few frames, for screens that keep a loading animation.
Future<void> _settle(WidgetTester tester) async {
  for (var i = 0; i < 10; i++) {
    await tester.pump(const Duration(milliseconds: 100));
  }
}

void main() {
  testWidgets('shows the launch screen while the session loads', (
    tester,
  ) async {
    final session = SessionController(MemoryTokenStore());
    await tester.pumpWidget(SolarisApp(session: session));
    await tester.pump();
    expect(byId(ScreenIds.launch), findsOneWidget);
    expect(findText('YOUR OWN SMALL CINEMA'), findsOneWidget);
  });

  testWidgets('a signed-out user starts at Welcome', (tester) async {
    await _signedOut(tester);
    expect(byId(ScreenIds.welcome), findsOneWidget);
  });

  testWidgets('a signed-out user cannot open a signed-in screen', (
    tester,
  ) async {
    final app = await _signedOut(tester);
    for (final path in ['/rooms', Paths.film(603), Paths.cinema('deniz')]) {
      await app.go(tester, path);
      expect(byId(ScreenIds.welcome), findsOneWidget, reason: path);
    }
    expect(app.session.status, SessionStatus.signedOut);
  });

  testWidgets('a signed-in user lands on Home with the four tabs', (
    tester,
  ) async {
    await _signedIn(tester);
    expect(byId(ScreenIds.home), findsOneWidget);
    for (final tab in ['home', 'search', 'rooms', 'profile']) {
      expect(byId('C-BOTTOM-NAV.$tab'), findsOneWidget);
    }
  });

  testWidgets('the tabs open Search, Rooms and Profile', (tester) async {
    await _signedIn(tester);
    for (final (tab, screen) in [
      ('search', ScreenIds.search),
      ('rooms', ScreenIds.rooms),
      ('profile', ScreenIds.myCinema),
      ('home', ScreenIds.home),
    ]) {
      await tester.tap(byId('C-BOTTOM-NAV.$tab'));
      await tester.pumpAndSettle();
      expect(byId(screen), findsOneWidget, reason: tab);
    }
  });

  testWidgets('the bell counts unread and opens the notification center', (
    tester,
  ) async {
    await _signedIn(tester, unread: {'unread': 4});
    expect(find.bySemanticsLabel('Notifications, 4 unread'), findsOneWidget);
    await tester.tap(byId('${ScreenIds.home}.bell'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.notifications), findsOneWidget);
    expect(byId('C-BOTTOM-NAV.home'), findsNothing);

    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.home), findsOneWidget);
  });

  testWidgets('Profile has Settings in its app bar', (tester) async {
    await _signedIn(tester);
    await tester.tap(byId('C-BOTTOM-NAV.profile'));
    await tester.pumpAndSettle();
    await tester.tap(byId('${ScreenIds.myCinema}.settings'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.settings), findsOneWidget);
  });

  group('system back (UI-179)', () {
    testWidgets('on another tab goes to Home first, then leaves the app', (
      tester,
    ) async {
      final exits = _recordAppExits(tester);
      await _signedIn(tester);
      await tester.tap(byId('C-BOTTOM-NAV.search'));
      await tester.pumpAndSettle();

      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.home), findsOneWidget);
      expect(exits, isEmpty);

      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(exits, ['SystemNavigator.pop']);
    });

    testWidgets('a pushed screen goes back to its tab', (tester) async {
      final exits = _recordAppExits(tester);
      final app = await _signedIn(tester);
      await tester.tap(byId('C-BOTTOM-NAV.rooms'));
      await tester.pumpAndSettle();
      unawaited(
        SolarisApp.routerOf(tester.element(byId(ScreenIds.rooms)))
            .push(Paths.film(603)),
      );
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.film), findsOneWidget);

      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.rooms), findsOneWidget);
      expect(exits, isEmpty);
      expect(app.session.status, SessionStatus.signedIn);
    });

    testWidgets('tapping the current tab returns to its root', (tester) async {
      await _signedIn(tester);
      await tester.tap(byId('C-BOTTOM-NAV.home'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.home), findsOneWidget);
    });
  });

  testWidgets('the bottom nav hides while the keyboard is open (UI-180)', (
    tester,
  ) async {
    await _signedIn(tester);
    tester.view.viewInsets = const FakeViewPadding(bottom: 300);
    addTearDown(tester.view.resetViewInsets);
    await tester.pumpAndSettle();
    expect(byId('C-BOTTOM-NAV.home'), findsNothing);
    tester.view.resetViewInsets();
    await tester.pumpAndSettle();
    expect(byId('C-BOTTOM-NAV.home'), findsOneWidget);
  });

  testWidgets('signing in moves to Home, signing out back to Welcome', (
    tester,
  ) async {
    final app = await _signedOut(tester);
    await app.session.signIn(storedTokens);
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.home), findsOneWidget);
    await app.session.signOut();
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.welcome), findsOneWidget);
  });

  testWidgets('a suspended account sees only the suspended screen', (
    tester,
  ) async {
    final app = await _signedIn(tester);
    await app.session.markSuspended();
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.suspended), findsOneWidget);
    await app.go(tester, Paths.home);
    expect(byId(ScreenIds.suspended), findsOneWidget);
  });

  testWidgets(
    'restarting while suspended opens the suspended screen (UI-162)',
    (tester) async {
      final app = await _signedIn(tester);
      await app.session.markSuspended();
      await tester.pumpAndSettle();

      // A new start of the app over the same phone storage.
      final restarted = await TestApp.pump(
        tester,
        handler: (_) => apiError(404, 'not_found'),
        store: app.store,
      );
      expect(restarted.session.status, SessionStatus.suspended);
      expect(byId(ScreenIds.suspended), findsOneWidget);
      expect(byId(ScreenIds.welcome), findsNothing);
    },
  );

  testWidgets(
    'logging in after the session ended returns to the screen (UI-171)',
    (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: (request) {
          if (request.path == '/api/auth/login') return json(200, tokenJson());
          return _api()(request);
        },
        stored: storedTokens,
      );
      final router = GoRouter.of(tester.element(find.byType(Scaffold).first));
      router.go(Paths.cinema('deniz'));
      await _settle(tester);
      await app.session.expire();
      await _settle(tester);
      expect(byId(ScreenIds.logIn), findsOneWidget);

      // Through Log in, as the user does.
      await tester.enterText(
        byId('${ScreenIds.logIn}.email'),
        'ece@solaris.test',
      );
      await tester.enterText(byId('${ScreenIds.logIn}.password'), 'popcorn');
      await tester.tap(byId('${ScreenIds.logIn}.log-in'));
      await _settle(tester);
      expect(
        router.routerDelegate.currentConfiguration.last.matchedLocation,
        Paths.cinema('deniz'),
      );
      // Over Home, so there is a way back (MCA-032).
      router.pop();
      await _settle(tester);
      expect(byId(ScreenIds.home), findsOneWidget);
    },
  );

  testWidgets('the messages of a session go when it ends', (tester) async {
    final app = await _signedIn(tester);
    var undone = 0;
    showToast(
      tester.element(byId(ScreenIds.home)),
      'Removed from your watchlist',
      actionLabel: 'Undo',
      onAction: () => undone++,
    );
    await _settle(tester);
    expect(find.text('Undo'), findsOneWidget);
    await app.session.expire();
    await _settle(tester);
    expect(find.text('Undo'), findsNothing);
    expect(undone, 0);
  });

  // MCA-032, MCB-042: a shared phone. The address of the first user's screen is private to them.
  for (final known in [true, false]) {
    testWidgets(
      'another account that logs in after an expired session starts at Home '
      '(${known ? 'the first account is known' : 'the first account was never read'})',
      (tester) async {
        final app = await TestApp.pump(
          tester,
          handler: (request) {
            if (request.path == '/api/auth/login') {
              return json(
                200,
                tokenJson(
                  user: {
                    ...meJson(username: 'bora', email: 'bora@solaris.test'),
                    'id': '0193a5d2-0000-7000-8000-0000000000b0',
                  },
                ),
              );
            }
            if (!known) return apiError(404, 'not_found');
            return _api()(request);
          },
          stored: storedTokens,
        );
        final router = GoRouter.of(tester.element(find.byType(Scaffold).first));
        router.go(Paths.room('r1'));
        await _settle(tester);
        await app.session.expire();
        await _settle(tester);
        await tester.enterText(
          byId('${ScreenIds.logIn}.email'),
          'bora@solaris.test',
        );
        await tester.enterText(byId('${ScreenIds.logIn}.password'), 'popcorn');
        await tester.tap(byId('${ScreenIds.logIn}.log-in'));
        await _settle(tester);
        expect(byId(ScreenIds.home), findsOneWidget);
        expect(
          router.routerDelegate.currentConfiguration.last.matchedLocation,
          Paths.home,
        );
      },
    );
  }

  testWidgets('an expired session lands on Log in', (tester) async {
    final app = await _signedIn(tester);
    await app.session.expire();
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.logIn), findsOneWidget);
  });

  testWidgets('an unknown address shows Not found; Go back leads Home', (
    tester,
  ) async {
    final app = await _signedIn(tester);
    await app.go(tester, '/no-such-page');
    expect(byId(ScreenIds.notFound), findsOneWidget);
    expect(findText('Nothing here'), findsOneWidget);
    await tester.tap(byId('${ScreenIds.notFound}.go-back'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.home), findsOneWidget);
  });

  group('every screen of the design has its route', () {
    final routes = <String, String>{
      Paths.home: ScreenIds.home,
      Paths.search('pina'): ScreenIds.search,
      Paths.rooms: ScreenIds.rooms,
      Paths.profile: ScreenIds.myCinema,
      Paths.film(603): ScreenIds.film,
      Paths.person(7): ScreenIds.person,
      Paths.soon: ScreenIds.comingSoon,
      Paths.cinema('deniz'): ScreenIds.visitedCinema,
      Paths.lists('deniz'): ScreenIds.lists,
      Paths.list('l1'): ScreenIds.listDetail,
      Paths.newList: ScreenIds.listEditor,
      Paths.listEdit('l1'): ScreenIds.listEditor,
      Paths.profilePhoto: ScreenIds.profilePhoto,
      Paths.profileEdit: ScreenIds.aboutEditor,
      Paths.favorites: ScreenIds.favoritesPicker,
      Paths.logFilm: ScreenIds.logFilm,
      Paths.review(603): ScreenIds.reviewEditor,
      Paths.diary('deniz'): ScreenIds.diary,
      Paths.diaryEntry('e1'): ScreenIds.diaryEntry,
      Paths.watchlist(): ScreenIds.watchlist,
      Paths.twins('requests'): ScreenIds.twins,
      Paths.notifications: ScreenIds.notifications,
      Paths.verified: ScreenIds.verifiedIntro,
      Paths.verifiedApply: ScreenIds.verifiedForm,
      Paths.verifiedStatus: ScreenIds.verifiedStatus,
      Paths.discoverRooms: ScreenIds.discoverRooms,
      Paths.createRoom: ScreenIds.createRoom,
      Paths.joinWithCode: ScreenIds.joinWithCode,
      Paths.room('r1'): ScreenIds.room,
      Paths.roomPreview('r1'): ScreenIds.roomPreview,
      Paths.roomInfo('r1'): ScreenIds.roomInfo,
      Paths.roomMembers('r1'): ScreenIds.members,
      Paths.removedUsers('r1'): ScreenIds.removedUsers,
      Paths.roomInvites('r1'): ScreenIds.invites,
      Paths.night('n1'): ScreenIds.movieNight,
      Paths.nightVote('n1'): ScreenIds.swipeVoting,
      Paths.nightResult('n1'): ScreenIds.nightResult,
      Paths.nightCountdown('n1'): ScreenIds.nightCountdown,
      Paths.nightLive('n1'): ScreenIds.liveNight,
      Paths.event('e1'): ScreenIds.filmEvent,
      Paths.newNight('r1'): ScreenIds.createNight,
      Paths.newEvent('r1'): ScreenIds.createEvent,
      Paths.settings: ScreenIds.settings,
      Paths.region: ScreenIds.region,
      Paths.account: ScreenIds.account,
      Paths.changeUsername: ScreenIds.changeUsername,
      Paths.changePassword: ScreenIds.changePassword,
      Paths.setPassword: ScreenIds.setPassword,
      Paths.privacy: ScreenIds.privacy,
      Paths.blockedUsers: ScreenIds.blockedUsers,
    };
    testWidgets('signed in, each path opens its screen', (tester) async {
      final app = await _signedIn(tester);
      for (final MapEntry(key: path, value: id) in routes.entries) {
        await app.go(tester, path);
        expect(byId(id), findsOneWidget, reason: path);
      }
      // The preview opens only with what it previews (its `extra`), else Privacy.
      await app.go(
        tester,
        Paths.privacyPreview,
        extra: PrivacyPreview(
          settings: PrivacySettings.fromJson(const {
            'diary': 'public',
            'lists': 'public',
            'profile': 'public',
            'stats': 'public',
            'watchlist': 'public',
            'reviews': 'public',
            'use_ratings_for_twins': true,
          }),
          viewer: Viewer.visitor,
        ),
      );
      expect(byId(ScreenIds.privacyPreview), findsOneWidget);
      await app.go(tester, Paths.privacyPreview);
      expect(byId(ScreenIds.privacy), findsOneWidget);
    });

    testWidgets('signed out, the public screens open', (tester) async {
      final app = await _signedOut(tester);
      for (final (path, id) in [
        (Paths.welcome, ScreenIds.welcome),
        (Paths.logIn, ScreenIds.logIn),
        (Paths.createAccount, ScreenIds.createAccount),
        (Paths.forgotPassword, ScreenIds.forgotPassword),
      ]) {
        await app.go(tester, path);
        expect(byId(id), findsOneWidget, reason: path);
      }
      // Check your inbox opens only with the address it names (its `extra`), else Welcome.
      await app.go(
        tester,
        Paths.checkInbox,
        extra: const CheckInbox(email: 'ada@solaris.test'),
      );
      expect(byId(ScreenIds.checkInbox), findsOneWidget);
      await app.go(tester, Paths.checkInbox);
      expect(byId(ScreenIds.welcome), findsOneWidget);
    });

    test('ids in links stay one path segment', () {
      expect(Paths.cinema('a/b'), '/u/a%2Fb');
      expect(Paths.room('r 1'), '/rooms/r%201');
      expect(Paths.search('pina bausch'), '/search?q=pina+bausch');
      expect(Paths.diary(), '/diary');
      expect(Paths.chat(), Paths.rooms);
      expect(Paths.chat('c1'), '/rooms/c1');
    });
  });

  group('redirectFor', () {
    test('an expired session or logging out everywhere sends to Log in', () {
      for (final ended in [
        SessionEnd.expired,
        SessionEnd.loggedOutEverywhere,
      ]) {
        expect(
          redirectFor(SessionStatus.signedOut, '/home', ended: ended),
          '/login',
        );
      }
    });

    test('logging out on this phone or a deleted account: Welcome', () {
      for (final ended in [SessionEnd.loggedOut, SessionEnd.deleted]) {
        expect(
          redirectFor(SessionStatus.signedOut, '/home', ended: ended),
          '/welcome',
        );
      }
    });

    test('a new Google account chooses a username first', () {
      expect(
        redirectFor(SessionStatus.signedIn, '/home', choosingUsername: true),
        Paths.chooseUsername,
      );
      expect(
        redirectFor(SessionStatus.signedIn, Paths.chooseUsername),
        Paths.home,
      );
    });

    test('after logging in again, back to the remembered screen (UI-171)', () {
      expect(
        redirectFor(
          SessionStatus.signedIn,
          Paths.logIn,
          returnTo: '/lists/l1?view=grid',
        ),
        '/lists/l1?view=grid',
      );
      expect(
        redirectFor(
          SessionStatus.signedIn,
          Paths.chooseUsername,
          returnTo: '/rooms/r1',
        ),
        '/rooms/r1',
      );
    });

    test('which screen is remembered for after Log in (UI-171)', () {
      // An ended session, or a link opened while signed out.
      for (final ended in [
        null,
        SessionEnd.expired,
        SessionEnd.loggedOutEverywhere,
      ]) {
        expect(
          returnLocation(
            SessionStatus.signedOut,
            '/lists/l1?view=grid',
            ended: ended,
          ),
          '/lists/l1?view=grid',
          reason: '$ended',
        );
      }
      // Logging out on purpose or a deleted account forgets it.
      for (final ended in [SessionEnd.loggedOut, SessionEnd.deleted]) {
        expect(
          returnLocation(SessionStatus.signedOut, '/lists/l1', ended: ended),
          isNull,
        );
      }
      // Public screens, the launch and suspended screens, Home and other apps' addresses: none.
      for (final location in [
        ...Paths.public,
        Paths.launch,
        Paths.suspended,
        Paths.chooseUsername,
        Paths.home,
        '//evil.example/x',
        'https://evil.example/x',
      ]) {
        expect(
          returnLocation(SessionStatus.signedOut, location),
          isNull,
          reason: location,
        );
      }
      expect(returnLocation(SessionStatus.signedIn, '/lists/l1'), isNull);
    });

    test('signed in never sees the public screens or the launch screen', () {
      for (final path in [...Paths.public, Paths.launch, Paths.suspended]) {
        expect(
          redirectFor(SessionStatus.signedIn, path),
          Paths.home,
          reason: path,
        );
      }
      expect(redirectFor(SessionStatus.signedIn, Paths.film(1)), isNull);
    });
  });
}
