import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/design.dart';

import '../support/design.dart';

void main() {
  group('C-BOTTOM-NAV', () {
    testWidgets('four tabs with the acceptance ids; a tap selects', (
      tester,
    ) async {
      final selected = <int>[];
      await pumpDesign(
        tester,
        Align(
          alignment: Alignment.bottomCenter,
          child: BottomNav(currentIndex: 0, onSelect: selected.add),
        ),
      );
      for (final tab in ['home', 'search', 'rooms', 'profile']) {
        expect(byId('C-BOTTOM-NAV.$tab'), findsOneWidget, reason: tab);
      }
      await tester.tap(byId('C-BOTTOM-NAV.rooms'));
      await tester.tap(byId('C-BOTTOM-NAV.profile'));
      expect(selected, [2, 3]);
      expect(
        tester.getSize(byId('C-BOTTOM-NAV.home')).height,
        greaterThanOrEqualTo(48),
      );
    });

    testWidgets('the selected tab says so; the Rooms badge is read', (
      tester,
    ) async {
      await pumpDesign(
        tester,
        Align(
          alignment: Alignment.bottomCenter,
          child: BottomNav(currentIndex: 1, onSelect: (_) {}, roomsUnread: 3),
        ),
      );
      expect(
        tester.getSemantics(find.bySemanticsLabel('Search')),
        isSemantics(isSelected: true),
      );
      expect(find.bySemanticsLabel('Rooms, 3 unread'), findsOneWidget);
      expect(find.text('3'), findsOneWidget);
    });
  });

  group('C-BELL', () {
    testWidgets('no badge at 0, the count, 99+ above 99', (tester) async {
      Future<void> pump(int unread) => pumpDesign(
        tester,
        Center(
          child: Bell(id: 'M-HOME-01.bell', unread: unread, onPressed: () {}),
        ),
      );
      await pump(0);
      expect(find.bySemanticsLabel('Notifications'), findsOneWidget);
      await pump(4);
      expect(find.bySemanticsLabel('Notifications, 4 unread'), findsOneWidget);
      expect(find.text('4'), findsOneWidget);
      await pump(120);
      expect(find.text('99+'), findsOneWidget);
    });
  });

  group('C-APP-BAR', () {
    testWidgets('Back is labelled and pops; the title is read as written', (
      tester,
    ) async {
      await pumpDesign(
        tester,
        Builder(
          builder: (context) => Center(
            child: TextButton(
              onPressed: () => Navigator.of(context).push(
                MaterialPageRoute<void>(
                  builder: (_) => const Scaffold(
                    appBar: SolarisAppBar(id: 'M-FILM-01', title: 'Past Lives'),
                  ),
                ),
              ),
              child: const Text('open'),
            ),
          ),
        ),
      );
      await tester.tap(find.text('open'));
      await tester.pumpAndSettle();
      expect(find.text('PAST LIVES'), findsOneWidget);
      expect(find.bySemanticsLabel('Past Lives'), findsOneWidget);
      expect(find.byTooltip('Back'), findsOneWidget);
      await tester.tap(byId('M-FILM-01.back'));
      await tester.pumpAndSettle();
      expect(find.text('open'), findsOneWidget);
    });

    testWidgets('a tab root has no Back; the brand shows the wordmark', (
      tester,
    ) async {
      await pumpDesign(
        tester,
        const SolarisAppBar(brand: true),
        scaffold: true,
      );
      expect(find.byTooltip('Back'), findsNothing);
      expect(find.bySemanticsLabel('Solaris'), findsWidgets);
    });
  });

  group('SolarisScaffold (UI-180)', () {
    Widget form() => SolarisScaffold(
      id: 'M-ACCOUNT-03',
      appBar: const SolarisAppBar(title: 'Change password'),
      bottomAction: Button.primary(
        id: 'M-ACCOUNT-03.save',
        label: 'Save',
        expand: true,
        onPressed: () {},
      ),
      body: Column(
        children: [
          for (var i = 0; i < 8; i++)
            Padding(
              padding: const EdgeInsets.only(bottom: 16),
              child: SolarisTextField(
                id: 'M-ACCOUNT-03.field-$i',
                label: 'Field $i',
              ),
            ),
        ],
      ),
    );

    testWidgets('the primary button stays above a 300 dp keyboard', (
      tester,
    ) async {
      await pumpDesign(tester, form(), keyboard: 300, scaffold: false);
      final button = tester.getRect(byId('M-ACCOUNT-03.save'));
      expect(button.bottom, lessThanOrEqualTo(844 - 300));
    });

    testWidgets('the focused field scrolls into view above the keyboard', (
      tester,
    ) async {
      await pumpDesign(tester, form(), scaffold: false);
      await tester.showKeyboard(byId('M-ACCOUNT-03.field-7'));
      tester.view.viewInsets = const FakeViewPadding(bottom: 300);
      await tester.pumpAndSettle();
      final field = tester.getRect(byId('M-ACCOUNT-03.field-7'));
      final button = tester.getRect(byId('M-ACCOUNT-03.save'));
      expect(field.bottom, lessThanOrEqualTo(button.top));
      expect(button.bottom, lessThanOrEqualTo(844 - 300));
    });

    testWidgets('extendBehindAppBar lays the body under a transparent bar', (
      tester,
    ) async {
      Widget screen({required bool behind}) => SolarisScaffold(
        id: 'M-FILM-01',
        appBar: const SolarisAppBar(transparent: true),
        extendBehindAppBar: behind,
        scrollable: false,
        body: const SizedBox.expand(key: ValueKey('backdrop')),
      );
      await pumpDesign(tester, screen(behind: false), scaffold: false);
      expect(tester.getTopLeft(find.byKey(const ValueKey('backdrop'))).dy, 56);
      await pumpDesign(tester, screen(behind: true), scaffold: false);
      expect(tester.getTopLeft(find.byKey(const ValueKey('backdrop'))).dy, 0);
    });

    testWidgets('the screen id is on the root', (tester) async {
      await pumpDesign(tester, form(), scaffold: false);
      expect(byId('M-ACCOUNT-03'), findsOneWidget);
    });
  });
}
