import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/notification_center.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/chat/widgets.dart' show ChatAvatar;
import 'package:solaris/features/social/overlay.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../support/app.dart';
import 'fixtures.dart';

Arrival _arrival(int serial, {String kind = 'match_requested'}) => Arrival(
  NotificationView.fromJson(
    notice(
      id: 'n-$serial',
      kind: kind,
      text: 'Match request from mert',
      actor: user(mert, 'mert'),
      ago: Duration.zero,
    ),
  ),
  serial,
);

Future<(ValueNotifier<Arrival?>, List<String>, List<Arrival>)> _pump(
  WidgetTester tester, {
  String location = '/home',
}) async {
  final arrival = ValueNotifier<Arrival?>(null);
  final opened = <String>[];
  final dismissed = <Arrival>[];
  await tester.pumpWidget(
    MaterialApp(
      theme: SolarisTheme.dark(),
      home: NotificationBanner(
        arrival: arrival,
        onOpen: (shown, path) => opened.add(path),
        onDismiss: dismissed.add,
        location: () => location,
        child: const Scaffold(body: SizedBox.expand()),
      ),
    ),
  );
  return (arrival, opened, dismissed);
}

/// A page that clears the arrival while it is being built, as the notification center does
/// with `NotificationCenter.centerShown` in `didChangeDependencies`.
class _ClearsArrival extends StatefulWidget {
  const _ClearsArrival(this.arrival);

  final ValueNotifier<Arrival?> arrival;

  @override
  State<_ClearsArrival> createState() => _ClearsArrivalState();
}

class _ClearsArrivalState extends State<_ClearsArrival> {
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    widget.arrival.value = null;
  }

  @override
  Widget build(BuildContext context) => const Scaffold(body: Text('center'));
}

void main() {
  const id = ScreenIds.notificationBanner;

  testWidgets('M-NOTIF-02 an arrival slides in; a tap opens its target', (
    tester,
  ) async {
    final (arrival, opened, _) = await _pump(tester);
    expect(byId(id), findsNothing);
    arrival.value = _arrival(1);
    await tester.pumpAndSettle();
    expect(byId(id), findsOneWidget);
    expect(findText('Now · tap to open'), findsOneWidget);
    await tester.tap(byId(id));
    await tester.pumpAndSettle();
    expect(opened, ['/twins?tab=requests']);
  });

  // #485: the banner leads with the actor's photo, read with the session like chat's.
  testWidgets('the banner shows the actor\'s photo version', (tester) async {
    final (arrival, _, _) = await _pump(tester);
    arrival.value = Arrival(
      NotificationView.fromJson(
        notice(
          id: 'n-photo',
          kind: 'match_requested',
          text: 'Match request from mert',
          actor: {...user(mert, 'mert'), 'photo_version': 'v1'},
          ago: Duration.zero,
        ),
      ),
      9,
    );
    await tester.pumpAndSettle();
    final avatar = tester.widget<ChatAvatar>(find.byType(ChatAvatar));
    expect((avatar.username, avatar.photoVersion), ('mert', 'v1'));
  });

  testWidgets('it hides by itself after 5 seconds without marking read', (
    tester,
  ) async {
    final (arrival, opened, dismissed) = await _pump(tester);
    arrival.value = _arrival(2);
    await tester.pumpAndSettle();
    await tester.pump(const Duration(seconds: 5));
    expect(dismissed.single.serial, 2);
    expect(opened, isEmpty);
  });

  testWidgets('swiping it up dismisses it', (tester) async {
    final (arrival, _, dismissed) = await _pump(tester);
    arrival.value = _arrival(3);
    await tester.pumpAndSettle();
    await tester.fling(byId(id), const Offset(0, -300), 1000);
    await tester.pumpAndSettle();
    expect(dismissed.map((a) => a.serial), contains(3));
  });

  testWidgets('no banner for the screen already open (UI-183)', (tester) async {
    final (arrival, opened, dismissed) = await _pump(
      tester,
      location: '/twins?tab=requests',
    );
    arrival.value = _arrival(4);
    await tester.pumpAndSettle();
    expect(byId(id), findsNothing);
    expect(dismissed.single.serial, 4);
    expect(opened, isEmpty);
  });

  testWidgets(
    'opening the center while a banner shows hides it without an error',
    (tester) async {
      final arrival = ValueNotifier<Arrival?>(null);
      final navigator = GlobalKey<NavigatorState>();
      // As in the app: the banner sits above the navigator (`MaterialApp.builder`).
      await tester.pumpWidget(
        MaterialApp(
          theme: SolarisTheme.dark(),
          navigatorKey: navigator,
          builder: (context, child) => NotificationBanner(
            arrival: arrival,
            onOpen: (_, _) {},
            onDismiss: (_) {},
            child: child!,
          ),
          home: const Scaffold(body: SizedBox.expand()),
        ),
      );
      arrival.value = _arrival(5);
      await tester.pumpAndSettle();
      expect(byId(id), findsOneWidget);

      unawaited(
        navigator.currentState!.push(
          MaterialPageRoute<void>(builder: (_) => _ClearsArrival(arrival)),
        ),
      );
      await tester.pumpAndSettle();

      expect(tester.takeException(), isNull);
      expect(findText('center'), findsOneWidget);
      expect(byId(id), findsNothing);
    },
  );

  test(
    'a tap on a gone notification opens the center instead of its target',
    () async {
      final opened = <String>[];
      await openFromBanner(
        Future.value(true),
        '/twins?tab=requests',
        opened.add,
      );
      await openFromBanner(
        Future.value(false),
        '/twins?tab=requests',
        opened.add,
      );
      expect(opened, ['/twins?tab=requests', Paths.notifications]);
    },
  );
}
