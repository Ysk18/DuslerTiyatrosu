import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/matches/models/relation.dart';
import 'package:solaris/design/design.dart';

import '../support/design.dart';

void main() {
  group('C-CONFIRMATION', () {
    Future<bool?> Function() open(WidgetTester tester) {
      bool? answer;
      final context = tester.element(find.byType(Scaffold));
      showConfirmation(
        context,
        id: 'M-CHAT-07.leave-confirmation',
        title: 'Leave Slow Cinema Club?',
        text: "You won't see its messages any more.",
        confirmLabel: 'Leave',
      ).then((value) => answer = value);
      return () async => answer;
    }

    testWidgets('the verb answers true, Cancel false; Cancel has the focus', (
      tester,
    ) async {
      await pumpDesign(tester, const SizedBox());
      var answer = open(tester);
      await tester.pumpAndSettle();
      expect(findText('Leave Slow Cinema Club?'), findsOneWidget);
      final focused = FocusManager.instance.primaryFocus!.context!;
      expect(
        find.ancestor(
          of: find.byElementPredicate((element) => element == focused),
          matching: byId('M-CHAT-07.leave-confirmation.cancel'),
        ),
        findsOneWidget,
      );
      await tester.tap(byId('M-CHAT-07.leave-confirmation.confirm'));
      await tester.pumpAndSettle();
      expect(await answer(), isTrue);

      answer = open(tester);
      await tester.pumpAndSettle();
      await tester.tap(byId('M-CHAT-07.leave-confirmation.cancel'));
      await tester.pumpAndSettle();
      expect(await answer(), isFalse);
    });

    testWidgets(
      'the verb is the outlined destructive button; Cancel shows no focus ring on touch (RR-020)',
      (tester) async {
        await pumpDesign(tester, const SizedBox());
        open(tester);
        await tester.pumpAndSettle();
        final verb = tester.widget<Button>(
          find.byWidgetPredicate(
            (widget) =>
                widget is Button &&
                widget.id == 'M-CHAT-07.leave-confirmation.confirm',
          ),
        );
        expect(verb.variant, ButtonVariant.destructive);

        // Cancel has the focus (for keyboards) but a touch screen shows no ring on it.
        expect(FocusManager.instance.highlightMode, FocusHighlightMode.touch);
        final cancel = tester.widget<Material>(
          find
              .descendant(
                of: byId('M-CHAT-07.leave-confirmation.cancel'),
                matching: find.byType(Material),
              )
              .first,
        );
        final side = (cancel.shape! as RoundedRectangleBorder).side;
        expect(side.width, lessThan(2));
      },
    );

    testWidgets('explicit ids keep a screen\'s existing acceptance ids', (
      tester,
    ) async {
      await pumpDesign(tester, const SizedBox());
      bool? answer;
      unawaited(
        showConfirmation(
          tester.element(find.byType(Scaffold)),
          id: 'M-ACCOUNT-01.log-out-of-all-devices',
          title: 'Log out of all devices?',
          text: 'Including this phone.',
          confirmLabel: 'Log out everywhere',
          confirmId: 'M-ACCOUNT-01.log-out-everywhere',
          cancelId: 'M-ACCOUNT-01.keep-sessions',
        ).then((value) => answer = value),
      );
      await tester.pumpAndSettle();
      expect(byId('M-ACCOUNT-01.log-out-of-all-devices'), findsOneWidget);
      expect(byId('M-ACCOUNT-01.keep-sessions'), findsOneWidget);
      await tester.tap(byId('M-ACCOUNT-01.log-out-everywhere'));
      await tester.pumpAndSettle();
      expect(answer, isTrue);
    });

    testWidgets('closing it some other way is a no', (tester) async {
      await pumpDesign(tester, const SizedBox());
      final answer = open(tester);
      await tester.pumpAndSettle();
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(await answer(), isFalse);
    });
  });

  testWidgets('C-TOAST shows the text and its action', (tester) async {
    var undone = 0;
    await pumpDesign(tester, const SizedBox());
    showToast(
      tester.element(find.byType(Scaffold)),
      'Added to your watchlist',
      actionLabel: 'Undo',
      onAction: () => undone++,
    );
    await tester.pumpAndSettle();
    expect(find.text('Added to your watchlist'), findsOneWidget);
    await tester.tap(find.text('Undo'));
    expect(undone, 1);
  });

  // MCA-004, MOB-018: with an action Flutter keeps a SnackBar until it is tapped.
  testWidgets('C-TOAST with an action goes after 6 s', (tester) async {
    await pumpDesign(tester, const SizedBox());
    showToast(
      tester.element(find.byType(Scaffold)),
      'Removed from your diary',
      actionLabel: 'Undo',
      onAction: () {},
    );
    await tester.pumpAndSettle();
    await tester.pump(const Duration(seconds: 5));
    expect(find.text('Undo'), findsOneWidget);
    await tester.pump(const Duration(seconds: 2));
    await tester.pumpAndSettle();
    expect(find.text('Undo'), findsNothing);
  });

  // MCA-005: under the sheet it could not be read.
  testWidgets('C-TOAST from a sheet lies over the sheet and works', (
    tester,
  ) async {
    var undone = 0;
    await pumpDesign(tester, const SizedBox());
    late BuildContext sheet;
    unawaited(
      showSolarisSheet<void>(
        context: tester.element(find.byType(Scaffold)),
        builder: (context) {
          sheet = context;
          return const SolarisBottomSheet(title: 'Add to list');
        },
      ),
    );
    await tester.pumpAndSettle();
    showToast(
      sheet,
      "Couldn't add the film",
      kind: ToastKind.error,
      actionLabel: 'Try again',
      onAction: () => undone++,
    );
    await tester.pump();
    expect(find.text("Couldn't add the film").hitTestable(), findsOneWidget);
    await tester.tap(find.text('Try again'));
    await tester.pump();
    expect(undone, 1);
    expect(find.text("Couldn't add the film"), findsNothing);
  });

  // MCA-052
  testWidgets('a person has one avatar colour whatever name is shown', (
    tester,
  ) async {
    await pumpDesign(
      tester,
      const Column(
        children: [
          Avatar(name: 'deniz'),
          UserChip(username: 'deniz', displayName: 'Deniz Aydın', link: false),
        ],
      ),
    );
    final colours = tester
        .widgetList<ColoredBox>(
          find.descendant(
            of: find.byType(Avatar),
            matching: find.byType(ColoredBox),
          ),
        )
        .map((box) => box.color);
    expect(colours, hasLength(2));
    expect(colours.first, colours.last);
  });

  testWidgets('C-EMPTY-STATE and C-ERROR-STATE offer their one action', (
    tester,
  ) async {
    var retried = 0;
    var acted = 0;
    await pumpDesign(
      tester,
      ListView(
        children: [
          EmptyState(
            id: 'M-CHAT-01.empty',
            title: 'No rooms yet',
            text: 'Join a public room or create your own.',
            actionLabel: 'Discover rooms',
            onAction: () => acted++,
          ),
          ErrorState(
            id: 'M-CHAT-01.error',
            inline: true,
            onRetry: () => retried++,
          ),
        ],
      ),
    );
    expect(findText('No rooms yet'), findsOneWidget);
    expect(findText('The reel slipped'), findsOneWidget);
    await tester.tap(byId('M-CHAT-01.empty.action'));
    await tester.tap(byId('M-CHAT-01.error.retry'));
    expect((acted, retried), (1, 1));
  });

  testWidgets('C-NOT-FOUND never says why; Go back and Go to Home', (
    tester,
  ) async {
    var back = 0;
    var home = 0;
    await pumpDesign(
      tester,
      NotFound(id: 'M-SYSTEM-01', onBack: () => back++, onHome: () => home++),
    );
    expect(findText('Nothing here'), findsOneWidget);
    expect(find.textContaining('blocked'), findsNothing);
    expect(find.textContaining('private'), findsNothing);
    await tester.tap(byId('M-SYSTEM-01.go-back'));
    await tester.tap(byId('M-SYSTEM-01.go-home'));
    expect((back, home), (1, 1));
  });

  testWidgets('C-SPOILER-VEIL hides the text from everyone until shown', (
    tester,
  ) async {
    await pumpDesign(
      tester,
      const Center(
        child: SpoilerVeil(
          id: 'M-FILM-01.review.show-spoiler',
          filmTitle: 'Aftersun',
          child: Text('The last scene is a memory.'),
        ),
      ),
    );
    expect(find.bySemanticsLabel('Spoiler: Aftersun. Show'), findsOneWidget);
    expect(find.bySemanticsLabel('The last scene is a memory.'), findsNothing);
    await tester.tap(byId('M-FILM-01.review.show-spoiler'));
    await tester.pump();
    expect(
      find.bySemanticsLabel('The last scene is a memory.'),
      findsOneWidget,
    );
  });

  testWidgets('C-SKELETON is read once as Loading', (tester) async {
    await pumpDesign(tester, const Center(child: Skeleton.row()));
    expect(find.bySemanticsLabel('Loading'), findsOneWidget);
  });

  testWidgets('C-BANNER is a status the screen reader hears', (tester) async {
    await pumpDesign(
      tester,
      const SolarisBanner(
        id: 'C-BANNER.offline',
        kind: BannerKind.offline,
        text: "You're offline. Some things may not load.",
      ),
    );
    expect(
      find.descendant(
        of: byId('C-BANNER.offline'),
        matching: find.byWidgetPredicate(
          (widget) =>
              widget is Semantics && widget.properties.liveRegion == true,
        ),
      ),
      findsOneWidget,
    );
  });

  testWidgets('the inline C-BANNER card has a title, a text and an action', (
    tester,
  ) async {
    var tapped = 0;
    await pumpDesign(
      tester,
      Padding(
        padding: const EdgeInsets.all(16),
        child: SolarisBanner.inline(
          id: 'M-AUTH-04.e-mail-not-verified',
          tone: BannerTone.warning,
          title: 'Verify your e-mail first',
          text: 'We sent a link to ada@solaris.test.',
          action: TextButton(
            onPressed: () => tapped++,
            child: const Text('Resend link'),
          ),
        ),
      ),
    );
    final card = byId('M-AUTH-04.e-mail-not-verified');
    expect(
      find.descendant(
        of: card,
        matching: find.text('Verify your e-mail first'),
      ),
      findsOneWidget,
    );
    expect(
      find.descendant(
        of: card,
        matching: find.text('We sent a link to ada@solaris.test.'),
      ),
      findsOneWidget,
    );
    expect(
      find.descendant(
        of: card,
        matching: find.byWidgetPredicate(
          (widget) =>
              widget is Semantics && widget.properties.liveRegion == true,
        ),
      ),
      findsOneWidget,
    );
    await tester.tap(find.text('Resend link'));
    expect(tapped, 1);
  });

  testWidgets('C-DOTTED-BORDER draws around its child, dotted or dashed', (
    tester,
  ) async {
    await pumpDesign(
      tester,
      const Center(
        child: DashedBorder(
          style: DashStyle.dotted,
          radius: 4,
          child: Text('27 NOV'),
        ),
      ),
    );
    expect(find.text('27 NOV'), findsOneWidget);
    expect(
      find.ancestor(
        of: find.text('27 NOV'),
        matching: find.byWidgetPredicate(
          (widget) => widget is CustomPaint && widget.foregroundPainter != null,
        ),
      ),
      findsOneWidget,
    );
  });

  group('C-GOOGLE-BUTTON', () {
    testWidgets("Google's dark button: named, tappable, quiet while busy", (
      tester,
    ) async {
      var taps = 0;
      Future<void> pump({bool busy = false}) => pumpDesign(
        tester,
        Padding(
          padding: const EdgeInsets.all(16),
          child: GoogleButton(
            id: 'M-AUTH-01.google',
            busy: busy,
            onPressed: () => taps++,
          ),
        ),
      );
      await pump();
      expect(find.bySemanticsLabel('Continue with Google'), findsOneWidget);
      final material = tester.widget<Material>(
        find
            .descendant(
              of: byId('M-AUTH-01.google'),
              matching: find.byType(Material),
            )
            .first,
      );
      expect(material.color, GoogleButton.fill);
      expect(find.byType(GoogleLogo), findsOneWidget);
      await tester.tap(byId('M-AUTH-01.google'));
      expect(taps, 1);

      await pump(busy: true);
      await tester.tap(byId('M-AUTH-01.google'));
      expect(taps, 1);
      expect(find.byType(CircularProgressIndicator), findsOneWidget);
    });
  });

  group('C-RELATION-BUTTON', () {
    Future<void> pump(
      WidgetTester tester,
      Relation relation, {
      String? error,
    }) => pumpDesign(
      tester,
      Center(
        child: RelationButton(
          relation: relation,
          name: 'deniz',
          onSend: () {},
          onWithdraw: () {},
          onAccept: () {},
          onDecline: () {},
          onMessage: () {},
          error: error,
        ),
      ),
    );

    testWidgets('each relation has its action and the acceptance ids', (
      tester,
    ) async {
      await pump(tester, Relation.none);
      expect(byId('C-RELATION-BUTTON.send'), findsOneWidget);
      expect(
        find.bySemanticsLabel('Send match request to deniz'),
        findsOneWidget,
      );
      await pump(tester, Relation.requestSent);
      expect(byId('C-RELATION-BUTTON.withdraw'), findsOneWidget);
      await pump(tester, Relation.requestReceived);
      expect(byId('C-RELATION-BUTTON.accept'), findsOneWidget);
      expect(byId('C-RELATION-BUTTON.decline'), findsOneWidget);
      expect(
        find.bySemanticsLabel('Accept match request from deniz'),
        findsOneWidget,
      );
      await pump(
        tester,
        Relation.matched,
        error: "This person isn't available.",
      );
      expect(byId('C-RELATION-BUTTON.message'), findsOneWidget);
      expect(byId('C-RELATION-BUTTON.error'), findsOneWidget);
    });
  });

  test('the count and wait texts', () {
    expect(badgeCount(3), '3');
    expect(badgeCount(100), '99+');
    expect(shortWait(const Duration(days: 5, hours: 8)), '5d 8h');
    expect(shortWait(const Duration(hours: 2, minutes: 14)), '2h 14m');
    expect(shortWait(const Duration(seconds: 42)), '42s');
    expect(spokenWait(const Duration(days: 2, hours: 21)), '2 days 21 hours');
    expect(spokenWait(const Duration(minutes: 1)), '1 minute');
    expect(MatchBadge.score(0.004).percent, 1);
    expect(MatchBadge.score(0.936).percent, 94);
    expect(initialsOf('Deniz Aydın'), 'DA');
    expect(ratingText(3.5), '3.5');
    expect(ratingText(4), '4');
  });
}
