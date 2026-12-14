import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'harness.dart';

const lobbyOfAda = 'GET /api/profiles/ada';
const shelvesOfAda = 'GET /api/profiles/ada/shelves';
const myAccount = 'GET /api/auth/me';
const setAbout = 'PUT /api/profiles/me/about';
const editor = 'M-PROFILE-04';

Map<String, Object?> lobbyWith({String? name, String? bio}) => {
  ...lobby(),
  'display_name': name,
  'bio': bio,
};

/// Opens the cinema of ada as [viewer].
Future<FakeApi> open(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes, {
  String viewer = 'ada',
}) async {
  final api = FakeApi({
    myAccount: [ok(me(viewer))],
    shelvesOfAda: [ok(shelves([]))],
    ...routes,
  });
  await pumpAt(tester, '/u/ada', api);
  return api;
}

Future<void> openEditor(WidgetTester tester) async {
  await tester.tap(byId('M-PROFILE-02.edit-about'));
  await tester.pumpAndSettle();
}

Future<void> save(WidgetTester tester) async {
  await tester.ensureVisible(byId('$editor.save'));
  await tester.tap(byId('$editor.save'));
  await settle(tester);
}

bool saveEnabled(WidgetTester tester) =>
    tester
        .widget<FilledButton>(
          find.descendant(
            of: byId('$editor.save'),
            matching: find.byType(FilledButton),
          ),
        )
        .onPressed !=
    null;

void main() {
  testWidgets('the lobby shows the display name, the @username and the bio', (
    tester,
  ) async {
    await open(tester, {
      lobbyOfAda: [
        ok(lobbyWith(name: 'Ada Lovelace', bio: 'Slow cinema, loud popcorn.')),
      ],
    }, viewer: 'deniz');

    expect(find.text('Ada Lovelace'), findsOneWidget);
    expect(find.text('@ada'), findsOneWidget);
    expect(find.text('Slow cinema, loud popcorn.'), findsOneWidget);
    expect(byId('M-PROFILE-01.edit-about'), findsNothing);
  });

  testWidgets('without a display name the username is the name', (
    tester,
  ) async {
    await open(tester, {
      lobbyOfAda: [ok(lobbyWith())],
    }, viewer: 'deniz');

    expect(find.text('ada'), findsOneWidget);
    expect(find.text('@ada'), findsOneWidget);
    expect(find.text('Add a line about your taste'), findsNothing);
  });

  testWidgets('the owner without a bio is invited to write one', (
    tester,
  ) async {
    await open(tester, {
      lobbyOfAda: [ok(lobbyWith())],
    });

    expect(find.text('Add a line about your taste'), findsOneWidget);
    expect(byId('M-PROFILE-02.edit-about'), findsOneWidget);
  });

  testWidgets(
    'the owner edits name and bio and the lobby shows them (M-PROFILE-04)',
    (tester) async {
      final api = await open(tester, {
        lobbyOfAda: [
          ok(lobbyWith(name: 'Ada', bio: 'Old bio')),
          ok(lobbyWith(name: 'Ada Lovelace', bio: 'Slow cinema.')),
        ],
        setAbout: [
          ok({'display_name': 'Ada Lovelace', 'bio': 'Slow cinema.'}),
        ],
      });

      await openEditor(tester);
      expect(byId(editor), findsOneWidget);
      expect(find.text('Name and bio'), findsOneWidget);
      expect(find.text('3 / 50'), findsOneWidget);
      expect(find.text('7 / 300'), findsOneWidget);

      await tester.enterText(byId('$editor.name'), '  Ada Lovelace ');
      await tester.enterText(byId('$editor.bio'), 'Slow cinema.');
      await tester.pumpAndSettle();
      expect(find.text('15 / 50'), findsOneWidget);
      await save(tester);

      expect(api.bodies[setAbout], {
        'display_name': 'Ada Lovelace',
        'bio': 'Slow cinema.',
      });
      expect(byId(editor), findsNothing);
      expect(find.text('Name and bio saved'), findsOneWidget);
      expect(find.text('Ada Lovelace'), findsOneWidget);
      expect(find.text('Slow cinema.'), findsOneWidget);
    },
  );

  testWidgets('a blank bio is sent as none', (tester) async {
    final api = await open(tester, {
      lobbyOfAda: [ok(lobbyWith(name: 'Ada', bio: 'Old bio'))],
      setAbout: [
        ok({'display_name': 'Ada'}),
      ],
    });

    await openEditor(tester);
    await tester.enterText(byId('$editor.bio'), '   ');
    await save(tester);

    expect(api.bodies[setAbout], {'display_name': 'Ada'});
  });

  testWidgets('Save waits for a display name of at most 50 characters', (
    tester,
  ) async {
    await open(tester, {
      lobbyOfAda: [ok(lobbyWith())],
    });

    await openEditor(tester);
    // The username fills the empty name field, as it is the name the lobby shows.
    expect(saveEnabled(tester), isTrue);
    await tester.enterText(byId('$editor.name'), '   ');
    await tester.pumpAndSettle();
    expect(saveEnabled(tester), isFalse);

    await tester.enterText(byId('$editor.name'), 'a' * 60);
    await tester.pumpAndSettle();
    expect(find.text('50 / 50'), findsOneWidget);
    expect(saveEnabled(tester), isTrue);
  });

  testWidgets('the bio stops at 300 characters', (tester) async {
    await open(tester, {
      lobbyOfAda: [ok(lobbyWith(name: 'Ada'))],
    });

    await openEditor(tester);
    await tester.enterText(byId('$editor.bio'), 'b' * 320);
    await tester.pumpAndSettle();

    expect(find.text('300 / 300'), findsOneWidget);
  });

  testWidgets(
    'a refusal by the content filter shows the reason and keeps the texts',
    (tester) async {
      const reason =
          "This bio can't be saved: it contains a link to a blocked site. Edit it and save again.";
      await open(tester, {
        lobbyOfAda: [ok(lobbyWith(name: 'Ada'))],
        setAbout: [refused(422, 'validation', reason)],
      });

      await openEditor(tester);
      await tester.enterText(
        byId('$editor.bio'),
        'Free streams at bad.example',
      );
      await save(tester);

      expect(find.text(reason), findsOneWidget);
      expect(byId(editor), findsOneWidget);
      expect(find.text('Free streams at bad.example'), findsOneWidget);
      expect(saveEnabled(tester), isTrue);
    },
  );

  testWidgets('a failed save keeps the edits and offers Try again', (
    tester,
  ) async {
    final api = await open(tester, {
      lobbyOfAda: [ok(lobbyWith(name: 'Ada'))],
      setAbout: [
        refused(500, 'internal', 'Boom.'),
        ok({'display_name': 'Ada L.'}),
      ],
    });

    await openEditor(tester);
    await tester.enterText(byId('$editor.name'), 'Ada L.');
    await save(tester);

    expect(
      find.text("Couldn't save. Your changes are still here. Try again."),
      findsOneWidget,
    );
    expect(find.text('Try again'), findsOneWidget);

    await save(tester);
    expect(api.requests.where((r) => r == setAbout), hasLength(2));
    expect(byId(editor), findsNothing);
  });

  testWidgets('Cancel with changes asks before discarding them', (
    tester,
  ) async {
    final api = await open(tester, {
      lobbyOfAda: [ok(lobbyWith(name: 'Ada'))],
    });

    await openEditor(tester);
    await tester.enterText(byId('$editor.bio'), 'New words');
    await tester.tap(byId('$editor.cancel'));
    await tester.pumpAndSettle();

    expect(find.text('Discard changes?'), findsOneWidget);
    await tester.tap(byId('$editor.discard-dialog.cancel'));
    await tester.pumpAndSettle();
    expect(find.text('New words'), findsOneWidget);

    await tester.tap(byId('$editor.cancel'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$editor.discard-dialog.confirm'));
    await tester.pumpAndSettle();

    expect(byId(editor), findsNothing);
    expect(api.requests, isNot(contains(setAbout)));
  });

  testWidgets('Cancel without changes closes at once', (tester) async {
    await open(tester, {
      lobbyOfAda: [ok(lobbyWith(name: 'Ada'))],
    });

    await openEditor(tester);
    await tester.tap(byId('$editor.cancel'));
    await tester.pumpAndSettle();

    expect(find.text('Discard changes?'), findsNothing);
    expect(byId(editor), findsNothing);
  });

  testWidgets('header and editor fit a 360 × 800 phone at text scale 1.3', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    tester.platformDispatcher.textScaleFactorTestValue = 1.3;
    addTearDown(tester.view.reset);
    addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);

    await open(tester, {
      lobbyOfAda: [
        ok(lobbyWith(name: 'N' * 50, bio: 'Words and more words. ' * 13)),
      ],
    });
    expect(tester.takeException(), isNull);

    await openEditor(tester);
    expect(tester.takeException(), isNull);
    expect(byId('$editor.save'), findsOneWidget);
  });
}
