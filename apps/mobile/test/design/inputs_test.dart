import 'package:flutter/material.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/design.dart';

import '../support/design.dart';

void main() {
  group('C-RATING-INPUT', () {
    testWidgets('a star gives it whole; the same star again gives the half', (
      tester,
    ) async {
      double? value;
      await pumpDesign(
        tester,
        StatefulBuilder(
          builder: (context, setState) => Center(
            child: RatingInput(
              id: 'M-FILM-01.rating',
              value: value,
              onChanged: (next) => setState(() => value = next),
            ),
          ),
        ),
      );
      await tester.tap(byId('M-FILM-01.rating.star-4'));
      await tester.pump();
      expect(value, 4);
      await tester.tap(byId('M-FILM-01.rating.star-4'));
      await tester.pump();
      expect(value, 3.5);
      expect(
        tester.getSize(byId('M-FILM-01.rating.star-1')),
        const Size(48, 48),
      );
    });

    testWidgets(
      'a tap anywhere on a star gives that star; the half needs a second tap (RR-022)',
      (tester) async {
        double? value;
        await pumpDesign(
          tester,
          StatefulBuilder(
            builder: (context, setState) => Center(
              child: RatingInput(
                id: 'M-DIARY-01.rating',
                value: value,
                onChanged: (next) => setState(() => value = next),
              ),
            ),
          ),
        );
        final star4 = tester.getRect(byId('M-DIARY-01.rating.star-4'));
        // Left of the star's centre, where the old half target was.
        await tester.tapAt(star4.centerLeft + const Offset(10, 0));
        await tester.pump();
        expect(value, 4);
        await tester.tapAt(star4.center - const Offset(2, 0));
        await tester.pump();
        expect(value, 3.5);
        await tester.tap(byId('M-DIARY-01.rating.star-1'));
        await tester.pump();
        expect(value, 1);
        expect(byId('M-DIARY-01.rating.stars-3-5'), findsNothing);
      },
    );

    testWidgets('dragging across the stars scrubs in half stars', (
      tester,
    ) async {
      double? value;
      await pumpDesign(
        tester,
        StatefulBuilder(
          builder: (context, setState) => Center(
            child: RatingInput(
              id: 'M-DIARY-01.rating',
              value: value,
              onChanged: (next) => setState(() => value = next),
            ),
          ),
        ),
      );
      final star1 = tester.getRect(byId('M-DIARY-01.rating.star-1'));
      final star3 = tester.getRect(byId('M-DIARY-01.rating.star-3'));
      final gesture = await tester.startGesture(star1.center);
      await gesture.moveTo(star1.center + const Offset(30, 0));
      await gesture.moveTo(star3.centerLeft + const Offset(10, 0));
      await gesture.up();
      await tester.pump();
      expect(value, 2.5);
    });

    testWidgets('device tools see every star by its id', (tester) async {
      final handle = tester.ensureSemantics();
      await pumpDesign(
        tester,
        Center(
          child: RatingInput(
            id: 'M-DIARY-01.rating',
            value: null,
            onChanged: (_) {},
          ),
        ),
      );
      for (final id in [
        'M-DIARY-01.rating.star-1',
        'M-DIARY-01.rating.star-5',
      ]) {
        expect(
          find.semantics.byPredicate((node) => node.identifier == id),
          findsOne,
          reason: id,
        );
      }
      handle.dispose();
    });

    testWidgets('screen readers get one slider moving by half a star', (
      tester,
    ) async {
      double? value = 3.5;
      await pumpDesign(
        tester,
        StatefulBuilder(
          builder: (context, setState) => Center(
            child: RatingInput(
              id: 'M-FILM-01.rating',
              value: value,
              onChanged: (next) => setState(() => value = next),
            ),
          ),
        ),
      );
      final node = tester.getSemantics(byId('M-FILM-01.rating'));
      expect(node.label, 'Rating');
      expect(node.value, '3.5 of 5');
      tester.semantics.performAction(
        find.semantics.byLabel('Rating'),
        SemanticsAction.increase,
      );
      await tester.pump();
      expect(value, 4);
    });
  });

  group('C-TEXT-FIELD', () {
    testWidgets('label, error with its id, and the counter near the limit', (
      tester,
    ) async {
      await pumpDesign(
        tester,
        const Padding(
          padding: EdgeInsets.all(16),
          child: SolarisTextField(
            id: 'M-AUTH-04.email',
            label: 'E-mail',
            errorText: 'Enter an e-mail address.',
            maxLength: 10,
          ),
        ),
      );
      expect(find.text('E-mail'), findsOneWidget);
      expect(byId('M-AUTH-04.email.error'), findsOneWidget);
      await tester.enterText(byId('M-AUTH-04.email'), 'abcdefghij');
      await tester.pump();
      expect(find.text('10 / 10'), findsOneWidget);
    });

    testWidgets('a prefix sits inside the field before the text', (
      tester,
    ) async {
      await pumpDesign(
        tester,
        const Padding(
          padding: EdgeInsets.all(16),
          child: SolarisTextField(
            id: 'M-AUTH-02.username',
            label: 'Username',
            prefixText: '@',
          ),
        ),
      );
      expect(
        find.descendant(
          of: byId('M-AUTH-02.username'),
          matching: find.text('@'),
        ),
        findsOneWidget,
      );
    });

    testWidgets('a hidden label is not drawn but still names the field', (
      tester,
    ) async {
      final semantics = tester.ensureSemantics();
      await pumpDesign(
        tester,
        const Padding(
          padding: EdgeInsets.all(16),
          child: SolarisTextField(
            id: 'M-SEARCH-02.field',
            label: 'Search films and people',
            hint: 'Films, people',
            kind: TextFieldKind.search,
            hideLabel: true,
          ),
        ),
      );
      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is Text && widget.data == 'Search films and people',
        ),
        findsNothing,
      );
      expect(
        find.bySemanticsLabel(RegExp('^Search films and people')),
        findsWidgets,
      );
      semantics.dispose();
    });

    testWidgets('a password can be shown', (tester) async {
      await pumpDesign(
        tester,
        const Padding(
          padding: EdgeInsets.all(16),
          child: SolarisTextField(
            id: 'M-AUTH-04.password',
            label: 'Password',
            kind: TextFieldKind.password,
          ),
        ),
      );
      EditableText field() => tester.widget(find.byType(EditableText));
      expect(field().obscureText, isTrue);
      await tester.tap(find.byTooltip('Show password'));
      await tester.pump();
      expect(field().obscureText, isFalse);
    });
  });

  testWidgets('C-CHIP and C-SEGMENTED say what is selected', (tester) async {
    String? picked;
    await pumpDesign(
      tester,
      Column(
        children: [
          SolarisChip(
            id: 'M-SEARCH-01.genre.drama',
            label: 'Drama',
            selected: true,
            onTap: () {},
          ),
          Segmented<String>(
            id: 'M-PRIVACY-01.level',
            value: 'matches',
            onChanged: (value) => picked = value,
            options: const [
              SegmentedOption(value: 'public', label: 'Public', id: 'public'),
              SegmentedOption(
                value: 'matches',
                label: 'Matches',
                id: 'matches',
              ),
              SegmentedOption(
                value: 'private',
                label: 'Only me',
                id: 'private',
              ),
            ],
          ),
        ],
      ),
    );
    expect(
      tester.getSemantics(byId('M-SEARCH-01.genre.drama')),
      isSemantics(isSelected: true),
    );
    await tester.tap(byId('M-PRIVACY-01.level.private'));
    expect(picked, 'private');
  });

  group('C-COMPOSER', () {
    testWidgets('Send is off while empty and sends the trimmed text', (
      tester,
    ) async {
      final sent = <String>[];
      await pumpDesign(
        tester,
        Align(
          alignment: Alignment.bottomCenter,
          child: Composer(id: 'M-CHAT-10.composer', onSend: sent.add),
        ),
      );
      await tester.tap(byId('M-CHAT-10.composer.send'));
      expect(sent, isEmpty);
      await tester.enterText(byId('M-CHAT-10.composer.field'), '  Tonight?  ');
      await tester.pump();
      await tester.tap(byId('M-CHAT-10.composer.send'));
      expect(sent, ['Tonight?']);
    });

    testWidgets('a removed member sees why instead of the field', (
      tester,
    ) async {
      await pumpDesign(
        tester,
        Composer(
          id: 'M-CHAT-10.composer',
          onSend: (_) {},
          disabledReason: "You can't send messages in this room.",
        ),
      );
      expect(
        find.text("You can't send messages in this room."),
        findsOneWidget,
      );
      expect(byId('M-CHAT-10.composer.field'), findsNothing);
    });
  });

  group('C-SWIPE-CARD', () {
    testWidgets('Yes and No are buttons; dragging right is Yes', (
      tester,
    ) async {
      final votes = <bool>[];
      await pumpDesign(
        tester,
        Center(
          child: SizedBox(
            width: 300,
            height: 600,
            child: SwipeCard(
              id: 'M-NIGHT-04.card',
              filmId: 1,
              title: 'Winter Sleep',
              onYes: () => votes.add(true),
              onNo: () => votes.add(false),
            ),
          ),
        ),
      );
      expect(find.bySemanticsLabel('Yes to Winter Sleep'), findsOneWidget);
      await tester.tap(byId('M-NIGHT-04.card.no'));
      await tester.drag(find.byType(AspectRatio), const Offset(200, 0));
      await tester.pumpAndSettle();
      expect(votes, [false, true]);
    });
  });
}
