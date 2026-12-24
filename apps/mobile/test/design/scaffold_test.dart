import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/design.dart';

import '../support/design.dart';

Widget _screen() => SolarisScaffold(
  id: 'M-TEST-01',
  appBar: const SolarisAppBar(id: 'M-TEST-01', title: 'Test'),
  showConnection: false,
  scrollable: false,
  body: const SizedBox.expand(key: ValueKey('body')),
  bottomAction: Button.primary(
    id: 'M-TEST-01.save',
    label: 'Save',
    expand: true,
    onPressed: () {},
  ),
);

void main() {
  testWidgets('a phone uses the whole width', (tester) async {
    await pumpDesign(tester, _screen(), scaffold: false);
    expect(tester.getRect(find.byKey(const ValueKey('body'))).width, 390);
  });

  testWidgets(
    'a tablet centres the body at 600 dp; the app bar stays full width (UI-067)',
    (tester) async {
      await pumpDesign(
        tester,
        _screen(),
        size: const Size(820, 1180),
        scaffold: false,
      );
      final body = tester.getRect(find.byKey(const ValueKey('body')));
      expect(body.width, contentMaxWidth);
      expect(body.left, (820 - contentMaxWidth) / 2);
      expect(tester.getRect(find.byType(SolarisAppBar)).width, 820);
      final save = tester.getRect(byId('M-TEST-01.save'));
      expect(save.left, greaterThanOrEqualTo(body.left));
      expect(save.right, lessThanOrEqualTo(body.right));
    },
  );

  testWidgets('in landscape the body keeps out of the cutout (UI-188)', (
    tester,
  ) async {
    tester.view.padding = const FakeViewPadding(left: 136);
    await pumpDesign(
      tester,
      _screen(),
      size: const Size(844, 390),
      scaffold: false,
    );
    final body = tester.getRect(find.byKey(const ValueKey('body')));
    expect(body.left, greaterThanOrEqualTo(136));
    expect(
      tester.getRect(byId('M-TEST-01.save')).left,
      greaterThanOrEqualTo(136),
    );
  });

  testWidgets(
    'a toast from the page before stands above the docked button, which '
    'stays free to tap (#515)',
    (tester) async {
      late BuildContext page;
      await pumpDesign(
        tester,
        Builder(
          builder: (context) {
            page = context;
            return const SizedBox.expand();
          },
        ),
      );
      var saved = 0;
      showToast(page, 'Username saved.');
      await tester.pumpAndSettle();
      unawaited(
        Navigator.of(page).push(
          MaterialPageRoute<void>(
            builder: (_) => SolarisScaffold(
              id: 'M-TEST-01',
              showConnection: false,
              body: const SizedBox.shrink(),
              bottomAction: Button.primary(
                id: 'M-TEST-01.save',
                label: 'Save',
                expand: true,
                onPressed: () => saved++,
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(find.text('Username saved.'), findsOneWidget);
      expect(
        tester.getRect(find.text('Username saved.')).bottom,
        lessThan(tester.getRect(byId('M-TEST-01.save')).top),
      );
      await tester.tap(byId('M-TEST-01.save'));
      expect(saved, 1);

      // Back on a page without docked buttons it is at the bottom again.
      Navigator.of(page).pop();
      await tester.pumpAndSettle();
      expect(
        tester.getRect(find.text('Username saved.')).bottom,
        greaterThan(780),
      );
      await tester.pump(const Duration(seconds: 7));
      await tester.pumpAndSettle();
      expect(find.text('Username saved.'), findsNothing);
    },
  );
}
