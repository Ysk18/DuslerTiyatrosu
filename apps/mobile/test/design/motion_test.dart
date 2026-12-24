import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/design.dart';

import '../support/design.dart';

void main() {
  double scaleOf(WidgetTester tester) => tester
      .widget<ScaleTransition>(
        find.descendant(
          of: find.byType(PressScale),
          matching: find.byType(ScaleTransition),
        ),
      )
      .scale
      .value;

  Widget button({VoidCallback? onPressed, bool reduced = false}) => Builder(
    builder: (context) => MediaQuery(
      data: MediaQuery.of(context).copyWith(disableAnimations: reduced),
      child: Center(
        child: Button.primary(
          id: 'C-BUTTON.save',
          label: 'Save',
          onPressed: onPressed,
        ),
      ),
    ),
  );

  group('a pressed button', () {
    testWidgets('gives way while it is held and springs back', (tester) async {
      await pumpDesign(tester, button(onPressed: () {}));
      expect(scaleOf(tester), 1);

      final finger = await tester.startGesture(
        tester.getCenter(byId('C-BUTTON.save')),
      );
      await tester.pumpAndSettle();
      expect(scaleOf(tester), closeTo(0.97, 0.0001));

      await finger.up();
      await tester.pumpAndSettle();
      expect(scaleOf(tester), 1);
    });

    testWidgets('gives way for a quick tap too', (tester) async {
      await pumpDesign(tester, button(onPressed: () {}));
      await tester.tap(byId('C-BUTTON.save'));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 90));
      expect(scaleOf(tester), lessThan(0.98));
      await tester.pumpAndSettle();
      expect(scaleOf(tester), 1);
    });

    testWidgets('springs back when it stops being usable under the finger', (
      tester,
    ) async {
      await pumpDesign(tester, button(onPressed: () {}));
      final finger = await tester.startGesture(
        tester.getCenter(byId('C-BUTTON.save')),
      );
      await tester.pumpAndSettle();
      await pumpDesign(tester, button());
      await finger.up();
      await tester.pumpAndSettle();
      expect(scaleOf(tester), 1);
    });

    testWidgets('stays still when it cannot be used, or under reduced motion', (
      tester,
    ) async {
      for (final still in [button(), button(onPressed: () {}, reduced: true)]) {
        await pumpDesign(tester, still);
        final finger = await tester.startGesture(
          tester.getCenter(byId('C-BUTTON.save')),
        );
        await tester.pump(const Duration(milliseconds: 200));
        await tester.pump(const Duration(milliseconds: 200));
        expect(scaleOf(tester), 1);
        await finger.up();
        await tester.pumpAndSettle();
      }
    });
  });

  testWidgets('a picture fades in when it arrives; one in memory just stays', (
    tester,
  ) async {
    Widget picture({int? frame, bool inMemory = false}) => Builder(
      builder: (context) =>
          fadeInImage(context, const SizedBox(), frame, inMemory),
    );
    AnimatedOpacity fade() => tester.widget(find.byType(AnimatedOpacity));

    await pumpDesign(tester, picture());
    expect(fade().opacity, 0);
    await pumpDesign(tester, picture(frame: 0));
    expect(fade().opacity, 1);
    await pumpDesign(tester, picture(inMemory: true));
    expect(find.byType(AnimatedOpacity), findsNothing);
  });
}
