import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/core/test_id.dart';

void main() {
  testWidgets('a widget test finds the element by its id', (tester) async {
    var taps = 0;
    await tester.pumpWidget(
      MaterialApp(
        home: TestId(
          'M-AUTH-04.log-in',
          child: FilledButton(
            onPressed: () => taps++,
            child: const Text('Log in'),
          ),
        ),
      ),
    );

    await tester.tap(find.byKey(const ValueKey('M-AUTH-04.log-in')));
    expect(taps, 1);
  });

  testWidgets('device tools see the id as the semantics identifier', (
    tester,
  ) async {
    final semantics = tester.ensureSemantics();
    await tester.pumpWidget(
      MaterialApp(home: TestId('M-HOME-01', child: const Text('Home'))),
    );

    final node = tester.getSemantics(find.byKey(const ValueKey('M-HOME-01')));
    expect(node.getSemanticsData().identifier, 'M-HOME-01');
    semantics.dispose();
  });

  test('ids follow the design ID and a kebab-case element name', () {
    expect(isValidTestId('M-HOME-01'), isTrue);
    expect(isValidTestId('M-AUTH-04.log-in'), isTrue);
    expect(isValidTestId('M-NIGHT-04.card.yes'), isTrue);
    expect(isValidTestId('C-BOTTOM-NAV.rooms'), isTrue);
    expect(isValidTestId('home'), isFalse);
    expect(isValidTestId('M-HOME-01.LogIn'), isFalse);
    expect(isValidTestId('M-HOME-01.'), isFalse);
  });

  test('a debug build refuses an id that does not follow the convention', () {
    expect(
      () => TestId('loginButton', child: const SizedBox()),
      throwsAssertionError,
    );
  });
}
