import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/design.dart';

import '../support/design.dart';

void main() {
  group('C-BUTTON', () {
    testWidgets('a tap runs it; it is at least 48 dp high', (tester) async {
      var taps = 0;
      await pumpDesign(
        tester,
        Center(
          child: Button.primary(
            id: 'C-BUTTON.save',
            label: 'Save',
            onPressed: () => taps++,
          ),
        ),
      );
      await tester.tap(byId('C-BUTTON.save'));
      expect(taps, 1);
      expect(
        tester.getSize(byId('C-BUTTON.save')).height,
        greaterThanOrEqualTo(48),
      );
    });

    testWidgets('disabled: no tap, and the reason under it', (tester) async {
      await pumpDesign(
        tester,
        const Center(
          child: Button.primary(
            id: 'C-BUTTON.save',
            label: 'Save',
            onPressed: null,
            disabledReason: 'Choose a reason to send.',
          ),
        ),
      );
      expect(find.text('Choose a reason to send.'), findsOneWidget);
      expect(
        tester.getSemantics(find.text('Save')),
        isSemantics(isEnabled: false, isButton: true),
      );
    });

    testWidgets('loading shows the verb and ignores taps', (tester) async {
      var taps = 0;
      await pumpDesign(
        tester,
        Center(
          child: Button.primary(
            id: 'C-BUTTON.send',
            label: 'Send report',
            loadingLabel: 'Sending',
            loading: true,
            onPressed: () => taps++,
          ),
        ),
      );
      expect(find.text('Sending'), findsOneWidget);
      await tester.tap(byId('C-BUTTON.send'));
      expect(taps, 0);
    });

    testWidgets('rate limited: counts down, refuses taps, then comes back', (
      tester,
    ) async {
      var taps = 0;
      await pumpDesign(
        tester,
        Center(
          child: Button.primary(
            id: 'C-BUTTON.send',
            label: 'Send',
            rateLimitedUntil: DateTime.now().add(const Duration(seconds: 42)),
            onPressed: () => taps++,
          ),
        ),
      );
      expect(find.text('Try again in 0:42'), findsOneWidget);
      await tester.tap(byId('C-BUTTON.send'));
      expect(taps, 0);
      await tester.pump(const Duration(seconds: 1));
      expect(find.text('Try again in 0:41'), findsOneWidget);
      await tester.pump(const Duration(seconds: 42));
      expect(find.text('Send'), findsOneWidget);
      await tester.tap(byId('C-BUTTON.send'));
      expect(taps, 1);
    });

    testWidgets('screen readers hear the semantic label', (tester) async {
      await pumpDesign(
        tester,
        Center(
          child: Button.primary(
            label: 'Accept',
            semanticLabel: 'Accept match request from deniz',
            onPressed: () {},
          ),
        ),
      );
      expect(
        find.bySemanticsLabel('Accept match request from deniz'),
        findsOneWidget,
      );
    });
  });

  test('formatWait: m:ss, h:mm:ss past an hour', () {
    expect(formatWait(const Duration(seconds: 42)), '0:42');
    expect(formatWait(const Duration(minutes: 1, seconds: 5)), '1:05');
    expect(
      formatWait(const Duration(hours: 1, minutes: 2, seconds: 3)),
      '1:02:03',
    );
  });
}
