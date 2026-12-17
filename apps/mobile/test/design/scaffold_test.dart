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
}
