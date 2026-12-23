import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../support/design.dart';
import '../visual/visual_harness.dart';

/// Labels on a 360 dp phone, measured with the app's own fonts.
void main() {
  setUpAll(loadAppFonts);

  testWidgets('"Matches only" stays in whole words when chosen, 360 dp wide '
      '(MOB-040)', (tester) async {
    await pumpDesign(
      tester,
      size: const Size(360, 800),
      Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s8),
        child: Segmented<int>(
          value: 1,
          onChanged: (_) {},
          options: const [
            SegmentedOption(value: 0, label: 'Public'),
            SegmentedOption(value: 1, label: 'Matches only'),
            SegmentedOption(value: 2, label: 'Private'),
          ],
        ),
      ),
    );
    final text = tester.renderObject<RenderParagraph>(
      find.descendant(
        of: find.text('Matches only'),
        matching: find.byType(RichText),
      ),
    );
    expect(
      text.getBoxesForSelection(
        const TextSelection(baseOffset: 0, extentOffset: 7),
      ),
      hasLength(1),
    );
  });

  testWidgets('the first button of an event card is not cut, 360 dp wide '
      '(MOB-033)', (tester) async {
    await pumpDesign(
      tester,
      size: const Size(360, 800),
      Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        child: EventCard(
          eventId: 'e-1',
          state: EventCardState.going,
          title: 'Alien',
          weekday: 'SAT',
          day: '14',
          time: '19:30',
          primaryAction: Button.secondary(
            label: 'I have a ticket',
            icon: Icons.check,
            onPressed: () {},
          ),
          secondaryAction: Button.secondary(label: 'Leave', onPressed: () {}),
        ),
      ),
    );
    final text = tester.renderObject<RenderParagraph>(
      find.descendant(
        of: find.text('I have a ticket'),
        matching: find.byType(RichText),
      ),
    );
    expect(text.didExceedMaxLines, isFalse);
  });
}
