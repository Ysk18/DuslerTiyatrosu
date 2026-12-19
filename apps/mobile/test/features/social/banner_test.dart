import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/notification_center.dart';
import 'package:solaris/app/screen_ids.dart';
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
}
