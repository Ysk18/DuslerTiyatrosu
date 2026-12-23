import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/social/data.dart';

import '../../support/app.dart';
import 'fixtures.dart';

const _intro = ScreenIds.verifiedIntro;
const _form = ScreenIds.verifiedForm;
const _status = ScreenIds.verifiedStatus;

void main() {
  testWidgets('signed out, the verified page goes to Welcome', (tester) async {
    final app = await TestApp.pump(
      tester,
      handler: (request) => apiError(401, 'unauthorized'),
    );
    await app.go(tester, Paths.verified);
    expect(byId(ScreenIds.welcome), findsOneWidget);
  });

  test('the description limit counts code points, as the server and the web do', () {
    // One thumbs-up with a skin tone: one character on screen, two code points.
    final thumbs = '\u{1F44D}\u{1F3FD}';
    expect(descriptionTooLong(thumbs * 250), isFalse);
    expect(descriptionTooLong(thumbs * 251), isTrue);
    expect(descriptionTooLong('a' * 500), isFalse);
    expect(descriptionTooLong('  ${'a' * 500}  '), isFalse);
  });

  group('M-VERIFIED-02 intro', () {
    testWidgets('without an application: the blue tick and Apply', (
      tester,
    ) async {
      await openSocial(
        tester,
        Paths.verified,
        (_) => {
          'GET /api/verification/me': {'application': null},
        },
      );
      expect(byId(_intro), findsOneWidget);
      expect(findText('The blue tick'), findsOneWidget);
      await tester.scrollUntilVisible(byId('$_intro.apply'), 300);
      await tapOn(tester, byId('$_intro.apply'));
      expect(byId(_form), findsOneWidget);
    });
  });

  group('M-VERIFIED-03 form', () {
    testWidgets('empty fields say what to fix and nothing is sent', (
      tester,
    ) async {
      final app = await openSocial(
        tester,
        Paths.verifiedApply,
        (_) => {
          'GET /api/verification/me': {'application': null},
        },
      );
      await tapOn(tester, byId('$_form.send'));
      expect(
        findText('Tell us a little about the account. This field is required.'),
        findsOneWidget,
      );
      expect(findText('Choose the kind of account.'), findsOneWidget);
      expect(app.to('/api/verification/applications'), isEmpty);
    });

    // #459: the minimum is said before sending, as on the web (W-VERIFIED-02).
    testWidgets('a short description shows the minimum and nothing is sent', (
      tester,
    ) async {
      final app = await openSocial(
        tester,
        Paths.verifiedApply,
        (_) => {
          'GET /api/verification/me': {'application': null},
        },
      );
      await tapOn(tester, byId('$_form.type.film-club'));
      await tester.enterText(byId('$_form.description'), 'Film club');
      await tester.enterText(byId('$_form.link'), 'kadikoyfilmclub.org');
      await tester.pumpAndSettle();
      expect(findText('At least 20 characters.'), findsOneWidget);
      await tapOn(tester, byId('$_form.send'));
      expect(
        findText(
          'Tell us a little about the account, in at least 20 characters.',
        ),
        findsOneWidget,
      );
      expect(app.to('/api/verification/applications'), isEmpty);

      // Twenty characters after trimming are enough: the hint goes.
      await tester.enterText(
        byId('$_form.description'),
        '  Weekly film club 2017  ',
      );
      await tester.pumpAndSettle();
      expect(findText('At least 20 characters.'), findsNothing);
    });

    testWidgets('sending adds https:// to a bare link, then shows pending', (
      tester,
    ) async {
      var sent = false;
      final app = await openSocial(
        tester,
        Paths.verifiedApply,
        (_) => {
          'GET /api/verification/me': (_) =>
              json(200, {'application': sent ? application() : null}),
          'POST /api/verification/applications': (_) {
            sent = true;
            return json(201, application());
          },
        },
      );
      await tapOn(tester, byId('$_form.type.film-club'));
      await tester.enterText(
        byId('$_form.description'),
        'We run weekly screenings and discussions in Kadıköy since 2017.',
      );
      await tester.enterText(byId('$_form.link'), 'kadikoyfilmclub.org');
      await tester.pumpAndSettle();
      await tapOn(tester, byId('$_form.send'));
      expect(TestApp.body(app.to('/api/verification/applications').single), {
        'account_type': 'film_club',
        'description':
            'We run weekly screenings and discussions in Kadıköy since 2017.',
        'link': 'https://kadikoyfilmclub.org',
      });
      expect(byId('$_status.pending'), findsOneWidget);
      expect(byId('$_status.apply-again'), findsNothing);
    });

    // #458: the server's refusal names its field first; the app marks that field only.
    for (final (message, field, other) in [
      (
        'Description mentions a link https://kadikoyfilmclub.org twice.',
        'description',
        'link',
      ),
      (
        'Link goes to a site that is blocked on Solaris.',
        'link',
        'description',
      ),
    ]) {
      testWidgets(
        'a refusal starting "${message.split(' ').first}" marks the $field',
        (tester) async {
          await openSocial(
            tester,
            Paths.verifiedApply,
            (_) => {
              'GET /api/verification/me': {'application': null},
              'POST /api/verification/applications': (_) =>
                  apiError(422, 'validation', message),
            },
          );
          await tapOn(tester, byId('$_form.type.film-club'));
          await tester.enterText(
            byId('$_form.description'),
            'We run weekly screenings and discussions in Kadıköy since 2017.',
          );
          await tester.enterText(byId('$_form.link'), 'kadikoyfilmclub.org');
          await tester.pumpAndSettle();
          await tapOn(tester, byId('$_form.send'));
          final shown = find.text(message);
          expect(shown, findsOneWidget);
          expect(
            find.descendant(of: byId('$_form.$field'), matching: shown),
            findsOneWidget,
          );
          expect(
            find.descendant(of: byId('$_form.$other'), matching: shown),
            findsNothing,
          );
        },
      );
    }

    testWidgets('a failed send keeps the answers', (tester) async {
      await openSocial(
        tester,
        Paths.verifiedApply,
        (_) => {
          'GET /api/verification/me': {'application': null},
          'POST /api/verification/applications': offline,
        },
      );
      await tapOn(tester, byId('$_form.type.critic'));
      await tester.enterText(
        byId('$_form.description'),
        'I review films for a weekly radio show in Ankara.',
      );
      await tester.enterText(byId('$_form.link'), 'https://k.org');
      await tester.pumpAndSettle();
      await tapOn(tester, byId('$_form.send'));
      expect(byId('$_form.error'), findsOneWidget);
      expect(findText("Couldn't send your application"), findsOneWidget);
      expect(find.text('https://k.org'), findsOneWidget);
    });

    testWidgets('after a rejection the last answers and the reason show', (
      tester,
    ) async {
      await openSocial(
        tester,
        Paths.verifiedApply,
        (_) => {
          'GET /api/verification/me': {
            'application': application(
              status: 'rejected',
              rejection: 'Please link a page that names this account.',
            ),
          },
        },
      );
      expect(byId(_form), findsOneWidget);
      expect(findText('Not approved this time'), findsOneWidget);
      expect(
        findText('Please link a page that names this account.'),
        findsOneWidget,
      );
      expect(find.text('https://kadikoyfilmclub.org'), findsOneWidget);
    });

    testWidgets(
      'the description counts to 500 and takes no more (BG-SOC-06, UI-151)',
      (tester) async {
        await openSocial(
          tester,
          Paths.verifiedApply,
          (_) => {
            'GET /api/verification/me': {'application': null},
          },
        );
        expect(find.text('0 / 500'), findsOneWidget);
        await tester.enterText(byId('$_form.description'), 'a' * 520);
        await tester.pumpAndSettle();
        expect(find.text('500 / 500'), findsOneWidget);
      },
    );

    testWidgets(
      'a kept description longer than 500 is refused before it is sent '
      '(BG-SOC-06)',
      (tester) async {
        final app = await openSocial(
          tester,
          Paths.verifiedApply,
          (_) => {
            'GET /api/verification/me': {
              'application': {
                ...application(
                  status: 'rejected',
                  rejection: 'Please link a page that names this account.',
                ),
                'description': 'b' * 560,
              },
            },
          },
        );
        await tapOn(tester, byId('$_form.send'));
        expect(
          find.text('The description must be 20–500 characters.'),
          findsOneWidget,
        );
        expect(
          app
              .to('/api/verification/applications')
              .where((request) => request.method == 'POST'),
          isEmpty,
        );
      },
    );

    testWidgets('while pending the form leads to the status', (tester) async {
      await openSocial(
        tester,
        Paths.verifiedApply,
        (_) => {
          'GET /api/verification/me': {'application': application()},
        },
      );
      expect(byId('$_status.pending'), findsOneWidget);
    });
  });

  group('M-VERIFIED-04 status', () {
    testWidgets('pending: what was sent', (tester) async {
      await openSocial(
        tester,
        Paths.verified,
        (_) => {
          'GET /api/verification/me': {'application': application()},
        },
      );
      expect(byId('$_status.pending'), findsOneWidget);
      expect(findText('Application sent'), findsOneWidget);
      expect(findText('kadikoyfilmclub.org'), findsOneWidget);
      expect(findText('13 Nov 2026'), findsOneWidget);
    });

    testWidgets('approved: Create a public room', (tester) async {
      await openSocial(
        tester,
        Paths.verified,
        (_) => {
          'GET /api/verification/me': {
            'application': application(status: 'approved'),
          },
        },
      );
      expect(byId('$_status.approved'), findsOneWidget);
      expect(findText("You're verified"), findsOneWidget);
      expect(byId('$_status.create-room'), findsOneWidget);
    });

    testWidgets('not approved: the reason and Apply again', (tester) async {
      await openSocial(
        tester,
        Paths.verified,
        (_) => {
          'GET /api/verification/me': {
            'application': application(
              status: 'rejected',
              rejection: 'Please link a page that names this account.',
            ),
          },
        },
      );
      expect(byId('$_status.not-approved'), findsOneWidget);
      expect(byId('$_status.reason'), findsOneWidget);
      await tapOn(tester, byId('$_status.apply-again'));
      expect(byId(_form), findsOneWidget);
    });

    testWidgets('tick removed, with a long reason', (tester) async {
      await openSocial(
        tester,
        Paths.verified,
        (_) => {
          'GET /api/verification/me': {
            'application': application(status: 'revoked', revocation: 'x' * 48),
          },
        },
      );
      expect(byId('$_status.tick-removed'), findsOneWidget);
      expect(findText('Your blue tick was removed'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });

    testWidgets('a failed load offers Try again', (tester) async {
      var calls = 0;
      await openSocial(
        tester,
        Paths.verified,
        (_) => {
          'GET /api/verification/me': (_) => ++calls == 1
              ? apiError(500, 'internal')
              : json(200, {'application': null}),
        },
      );
      await tapOn(tester, find.text('Try again'));
      expect(byId(_intro), findsOneWidget);
      expect(findText('The blue tick'), findsOneWidget);
    });
  });
}
