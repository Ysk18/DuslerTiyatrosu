import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../support/design.dart';

void main() {
  group('C-CHAT-BUBBLE', () {
    testWidgets(
      'the text carries `<id>.text`; https links are underlined spans',
      (tester) async {
        await pumpDesign(
          tester,
          const ChatBubble(
            id: 'M-CHAT-10.message.m-1',
            kind: BubbleKind.theirs,
            authorName: 'deniz',
            text: 'Trailer: https://example.com/trailer here',
          ),
        );

        final text = byId('M-CHAT-10.message.m-1.text');
        expect(text, findsOneWidget);
        final rich = tester.widget<RichText>(
          find.descendant(of: text, matching: find.byType(RichText)).first,
        );
        final spans = <TextSpan>[];
        rich.text.visitChildren((span) {
          if (span is TextSpan) spans.add(span);
          return true;
        });
        final link = spans.firstWhere(
          (span) => span.text == 'https://example.com/trailer',
        );
        expect(link.recognizer, isNotNull);
        expect(link.style?.decoration, TextDecoration.underline);
      },
    );

    testWidgets('the avatar and the name are 48 dp tall targets (RR-086)', (
      tester,
    ) async {
      var opened = 0;
      await pumpDesign(
        tester,
        ChatBubble(
          id: 'M-CHAT-10.message.m-3',
          kind: BubbleKind.theirs,
          authorName: 'deniz',
          text: 'Tonight?',
          onAuthorTap: () => opened++,
        ),
      );
      final row = tester.getRect(byId('M-CHAT-10.message.m-3'));
      final name = tester.getRect(find.text('deniz'));
      // Above the avatar, in its column, and just right of the name.
      await tester.tapAt(Offset(row.left + 16, row.top + 2));
      await tester.tapAt(Offset(name.right + 12, name.center.dy));
      expect(opened, 2);
      expect(row.height, greaterThanOrEqualTo(48));
    });

    testWidgets('a veiled spoiler keeps its text out of the tree until shown', (
      tester,
    ) async {
      await pumpDesign(
        tester,
        const ChatBubble(
          id: 'M-CHAT-10.message.m-2',
          kind: BubbleKind.theirs,
          authorName: 'selin',
          text: 'He never comes back.',
          spoiler: true,
          spoilerFilm: 'Aftersun',
        ),
      );

      expect(
        find.textContaining('He never comes back.', findRichText: true),
        findsNothing,
      );
      expect(byId('M-CHAT-10.message.m-2.text'), findsNothing);
      await tester.tap(byId('M-CHAT-10.message.m-2.show-spoiler'));
      await tester.pumpAndSettle();
      expect(byId('M-CHAT-10.message.m-2.text'), findsOneWidget);
      expect(
        find.textContaining('He never comes back.', findRichText: true),
        findsOneWidget,
      );
    });

    testWidgets('the deleted text is the screen\'s to say', (tester) async {
      await pumpDesign(
        tester,
        const ChatBubble(
          kind: BubbleKind.mine,
          deleted: true,
          deletedText: 'You deleted this message',
        ),
      );
      expect(find.text('You deleted this message'), findsOneWidget);
      expect(find.text('Message deleted'), findsNothing);
    });
  });

  group('C-TABS', () {
    testWidgets('underlined tabs: ids, the selected one, a count with words', (
      tester,
    ) async {
      String? picked;
      await pumpDesign(
        tester,
        SolarisTabs(
          id: 'M-TWINS-02.tab',
          tabs: const [
            TabItem('twins', 'Twins'),
            TabItem('requests', 'Requests', badge: 2, badgeLabel: '2 waiting'),
            TabItem('matches', 'Matches'),
          ],
          selected: 'twins',
          onSelect: (value) => picked = value,
        ),
      );

      expect(byId('M-TWINS-02.tab.twins'), findsOneWidget);
      expect(find.bySemanticsLabel('2 waiting'), findsOneWidget);
      expect(
        tester.getSemantics(byId('M-TWINS-02.tab.twins')),
        isSemantics(isSelected: true, isButton: true),
      );
      await tester.tap(byId('M-TWINS-02.tab.matches'));
      expect(picked, 'matches');
    });
  });

  group('C-MATCH-BADGE', () {
    testWidgets('the ring is amber and says MATCH under the number', (
      tester,
    ) async {
      await pumpDesign(
        tester,
        const MatchBadge(percent: 87, kind: MatchBadgeKind.ring),
      );
      expect(find.text('MATCH'), findsOneWidget);
      final paint = tester.widget<CustomPaint>(
        find.descendant(
          of: find.byType(MatchBadge),
          matching: find.byType(CustomPaint),
        ),
      );
      final context = tester.element(find.byType(MatchBadge));
      expect(
        (paint.painter! as MatchRingPainter).color,
        context.colors.warningText,
      );
    });
  });

  group('C-TEXT-FIELD', () {
    testWidgets('a large code is big mono text (M-CHAT-06)', (tester) async {
      await pumpDesign(
        tester,
        const SolarisTextField(
          id: 'M-CHAT-06.code',
          label: 'Invite code',
          kind: TextFieldKind.codeLarge,
        ),
      );
      final field = tester.widget<EditableText>(find.byType(EditableText));
      final context = tester.element(find.byType(EditableText));
      expect(field.style.fontFamily, context.type.monoS.fontFamily);
      expect(field.style.fontSize, greaterThanOrEqualTo(22));
    });
  });

  group('C-NOTIF-ROW', () {
    test('the key part: the name that starts it, else the first sentence', () {
      expect(
        splitNotificationText('mert sent you a match request', actor: 'mert'),
        ('mert', 'sent you a match request'),
      );
      expect(
        splitNotificationText('Your review was removed. It broke the rules.'),
        ('Your review was removed.', 'It broke the rules.'),
      );
      expect(splitNotificationText('Voting closes in 1 hour'), (
        'Voting closes in 1 hour',
        '',
      ));
    });
  });

  group('C-BLUE-TICK', () {
    testWidgets('a tick that explains itself opens M-VERIFIED-05', (
      tester,
    ) async {
      await pumpWithRouter(
        tester,
        const BlueTick(size: 20, explainFor: 'deniz'),
      );
      await tester.tap(find.byType(BlueTick));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.blueTickSheet), findsOneWidget);
      expect(find.text('deniz'), findsOneWidget);
      await tester.tap(byId('${ScreenIds.blueTickSheet}.view-cinema'));
      await tester.pumpAndSettle();
      expect(find.text('pushed /u/deniz'), findsOneWidget);
    });
  });

  group('C-EVENT-CARD', () {
    testWidgets('a cancelled event with nothing else shows its reason', (
      tester,
    ) async {
      await pumpWithRouter(
        tester,
        const EventCard(
          id: 'M-EVENT-03.card-e1',
          eventId: 'e1',
          state: EventCardState.cancelled,
          title: 'Kairo',
          weekday: 'Sun',
          day: '15',
          time: '21:00',
          disabledReason: 'Cancelled by deniz',
        ),
      );

      expect(findText('Cancelled by deniz'), findsOneWidget);
    });
  });

  group('the date picker', () {
    testWidgets('starts the week on Monday (en-GB, UI-190)', (tester) async {
      await pumpDesign(
        tester,
        Builder(
          builder: (context) => TextButton(
            onPressed: () => showSolarisDatePicker(
              context: context,
              initialDate: DateTime(2026, 11, 20),
              firstDate: DateTime(2026, 11, 1),
              lastDate: DateTime(2027, 5, 1),
            ),
            child: const Text('pick'),
          ),
        ),
      );
      await tester.tap(find.text('pick'));
      await tester.pumpAndSettle();

      // The weekday header reads M T W T F S S: Monday first.
      final heads = tester
          .widgetList<Text>(find.byType(Text))
          .map((text) => text.data)
          .where((data) => data != null && RegExp(r'^[MTWFS]$').hasMatch(data))
          .take(7)
          .toList();
      expect(heads, ['M', 'T', 'W', 'T', 'F', 'S', 'S']);
    });

    group('for a past day is the drawn sheet (MOB-016)', () {
      late List<DateTime?> picked;
      Future<void> open(WidgetTester tester) async {
        picked = [];
        await pumpDesign(
          tester,
          Builder(
            builder: (context) => Column(
              children: [
                const TextField(),
                TextButton(
                  onPressed: () async => picked.add(
                    await showSolarisDatePicker(
                      context: context,
                      initialDate: DateTime(2026, 11, 10),
                      firstDate: DateTime(1900),
                      lastDate: DateTime(2026, 11, 20),
                      helpText: 'Watched on',
                    ),
                  ),
                  child: const Text('pick'),
                ),
              ],
            ),
          ),
        );
        await tester.tap(find.byType(TextField));
        await tester.pumpAndSettle();
        await tester.tap(find.text('pick'));
        await tester.pumpAndSettle();
      }

      testWidgets('a day closes it; future days are not there to pick', (
        tester,
      ) async {
        await open(tester);
        expect(findText('Watched on'), findsOneWidget);
        expect(find.text("Future dates aren't available."), findsOneWidget);
        await tester.tap(find.text('21'));
        await tester.pumpAndSettle();
        expect(picked, isEmpty);
        await tester.tap(find.text('12'));
        await tester.pumpAndSettle();
        expect(picked, [DateTime(2026, 11, 12)]);
        // The field under it does not open the keyboard again (MOB-017).
        expect(tester.testTextInput.isVisible, isFalse);
      });

      testWidgets('Yesterday, and a year alone chooses nothing yet', (
        tester,
      ) async {
        await open(tester);
        await tester.tap(find.text('November 2026'));
        await tester.pumpAndSettle();
        await tester.tap(find.text('2025'));
        await tester.pumpAndSettle();
        expect(picked, isEmpty);
        await tester.tap(byId('C-DATE-SHEET.yesterday'));
        await tester.pumpAndSettle();
        expect(picked, [DateTime(2026, 11, 19)]);
      });
    });
  });

  testWidgets('a toast stands above the composer, also one from the page '
      'before (MOB-046)', (tester) async {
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
    final sent = <String>[];
    void clear() => expect(
      tester.getRect(find.text('You joined the room')).bottom,
      lessThan(tester.getRect(byId('M-CHAT-10.composer')).top),
    );
    showToast(page, 'You joined the room');
    await tester.pumpAndSettle();
    unawaited(
      Navigator.of(page).push(
        MaterialPageRoute<void>(
          builder: (_) => Scaffold(
            body: Column(
              children: [
                const Spacer(),
                Composer(id: 'M-CHAT-10.composer', onSend: sent.add),
              ],
            ),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    clear();
    await tester.enterText(byId('M-CHAT-10.composer.field'), 'hello');
    await tester.pump();
    await tester.tap(byId('M-CHAT-10.composer.send'));
    expect(sent, ['hello']);

    // Back on a page without a composer it is at the bottom again.
    Navigator.of(page).pop();
    await tester.pumpAndSettle();
    expect(
      tester.getRect(find.text('You joined the room')).bottom,
      greaterThan(780),
    );
    await tester.pump(const Duration(seconds: 7));
    await tester.pumpAndSettle();
    expect(find.text('You joined the room'), findsNothing);
  });
}
