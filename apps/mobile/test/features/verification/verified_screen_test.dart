import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/verification/verified_screen.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';

Finder byId(String id) => find.byKey(ValueKey(id));

const _me = 'GET /api/verification/me';
const _apply = 'POST /api/verification/applications';

/// Answers `"<METHOD> <path>"`; records every call with its JSON body.
class FakeApi {
  FakeApi(this.routes);

  final Map<String, ResponseBody Function()> routes;
  final calls = <String>[];
  final bodies = <Object?>[];

  Future<void> pump(WidgetTester tester) async {
    final dio = Dio(BaseOptions(baseUrl: 'http://solaris.test'))
      ..httpClientAdapter = FakeAdapter((request) {
        final key = '${request.method} ${request.path}';
        calls.add(key);
        if (request.data != null) {
          bodies.add(
            request.data is String
                ? jsonDecode(request.data as String)
                : request.data,
          );
        }
        final route = routes[key];
        return route == null ? apiError(404, 'not_found') : route();
      });
    await tester.pumpWidget(
      AppScope(
        session: SessionController(MemoryTokenStore(null)),
        api: SolarisApi(dio),
        child: MaterialApp(
          theme: SolarisTheme.dark(),
          home: const VerifiedScreen(),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }
}

Map<String, Object?> application({
  String status = 'pending',
  String type = 'film_club',
  String? decidedAt,
  String? reason,
  String? revokedAt,
  String? revocationReason,
  String createdAt = '2026-11-13T10:00:00Z',
}) => {
  'id': '0b9f7a1e-0000-4000-8000-000000000001',
  'account_type': type,
  'description': 'We run weekly screenings and discussions in Moda since 2017.',
  'link': 'https://modafilmclub.org',
  'status': status,
  'created_at': createdAt,
  'decided_at': decidedAt,
  'rejection_reason': reason,
  'revoked_at': revokedAt,
  'revocation_reason': revocationReason,
};

ResponseBody Function() me(Map<String, Object?>? app) =>
    () => json(200, {'application': app});

const form = ScreenIds.verifiedForm;

Future<void> openForm(WidgetTester tester) async {
  await tester.ensureVisible(byId('${ScreenIds.verifiedIntro}.apply'));
  await tester.tap(byId('${ScreenIds.verifiedIntro}.apply'));
  await tester.pumpAndSettle();
}

Future<void> fillForm(WidgetTester tester) async {
  await tester.tap(byId('$form.type.independent-cinema'));
  await tester.enterText(
    byId('$form.description'),
    '  A cinema with its own programme since 1998.  ',
  );
  await tester.enterText(byId('$form.link'), 'https://example-cinema.org');
  await tester.pump();
}

Future<void> send(WidgetTester tester) async {
  await tester.ensureVisible(byId('$form.send'));
  await tester.tap(byId('$form.send'));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets(
    'without an application it explains the blue tick (M-VERIFIED-02)',
    (tester) async {
      await FakeApi({_me: me(null)}).pump(tester);

      expect(byId(ScreenIds.verifiedIntro), findsOneWidget);
      expect(find.text('THE BLUE TICK'), findsOneWidget);
      expect(
        find.text(
          'It shows people that a film club, cinema, festival or critic on Solaris is the real one.',
        ),
        findsOneWidget,
      );
      expect(find.text('Festival'), findsOneWidget);
      expect(
        find.text('Create public rooms that anyone can find and join'),
        findsOneWidget,
      );
      expect(
        find.text("It isn't for personal or fan accounts"),
        findsOneWidget,
      );

      await openForm(tester);
      expect(byId(form), findsOneWidget);
      expect(find.text('APPLY FOR THE BLUE TICK'), findsOneWidget);

      await tester.ensureVisible(byId('$form.cancel'));
      await tester.tap(byId('$form.cancel'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.verifiedIntro), findsOneWidget);
    },
  );

  testWidgets('the form says what is missing and sends nothing', (
    tester,
  ) async {
    final api = FakeApi({_me: me(null)});
    await api.pump(tester);
    await openForm(tester);

    await tester.enterText(byId('$form.link'), 'modafilmclub');
    await send(tester);

    expect(find.text('Choose the kind of account.'), findsOneWidget);
    expect(
      find.text('Tell us a little about the account. This field is required.'),
      findsOneWidget,
    );
    expect(
      find.text('Enter a full web address, like https://example.com'),
      findsOneWidget,
    );
    expect(api.calls, isNot(contains(_apply)));
  });

  testWidgets('a description under 20 characters is too short', (tester) async {
    final api = FakeApi({_me: me(null)});
    await api.pump(tester);
    await openForm(tester);

    await tester.tap(byId('$form.type.critic'));
    await tester.enterText(byId('$form.description'), 'I write reviews.');
    await tester.enterText(byId('$form.link'), 'https://reviews.example.org');
    await tester.pump();
    expect(find.text('16 / 1000'), findsOneWidget);
    await send(tester);

    expect(find.text('Write at least 20 characters.'), findsOneWidget);
    expect(api.calls, isNot(contains(_apply)));
  });

  testWidgets('sending shows the application as sent (M-VERIFIED-04)', (
    tester,
  ) async {
    final api = FakeApi({
      _me: me(null),
      _apply: () => json(
        201,
        application(
          type: 'independent_cinema',
          createdAt: '2026-12-02T09:00:00Z',
        ),
      ),
    });
    await api.pump(tester);
    await openForm(tester);

    await fillForm(tester);
    await send(tester);

    expect(api.bodies, [
      {
        'account_type': 'independent_cinema',
        'description': 'A cinema with its own programme since 1998.',
        'link': 'https://example-cinema.org',
      },
    ]);
    expect(byId(ScreenIds.verifiedStatus), findsOneWidget);
    expect(find.text('Application sent'), findsOneWidget);
    expect(find.text('Independent cinema'), findsOneWidget);
    expect(find.text('2 Dec 2026'), findsOneWidget);
  });

  testWidgets('a pending application shows its answers and the date', (
    tester,
  ) async {
    await FakeApi({_me: me(application())}).pump(tester);

    expect(byId(ScreenIds.verifiedStatus), findsOneWidget);
    expect(find.text('PENDING'), findsOneWidget);
    expect(find.text('Application sent'), findsOneWidget);
    expect(find.text('Film club'), findsOneWidget);
    expect(find.text('https://modafilmclub.org'), findsOneWidget);
    expect(find.text('13 Nov 2026'), findsOneWidget);
    expect(
      find.text(
        "We'll let you know when it's reviewed. Solaris works as usual in the meantime.",
      ),
      findsOneWidget,
    );
    expect(byId('${ScreenIds.verifiedStatus}.apply-again'), findsNothing);
  });

  testWidgets('an approved application says the account is verified', (
    tester,
  ) async {
    await FakeApi({_me: me(application(status: 'approved'))}).pump(tester);

    expect(find.text('VERIFIED'), findsOneWidget);
    expect(find.text("You're verified"), findsOneWidget);
    expect(byId('${ScreenIds.verifiedStatus}.apply-again'), findsNothing);
  });

  testWidgets(
    'a rejection shows the reason and applies again with the last answers',
    (tester) async {
      await FakeApi({
        _me: me(
          application(
            status: 'rejected',
            decidedAt: '2026-11-20T10:00:00Z',
            reason: "The link doesn't show that this account runs the club.",
          ),
        ),
      }).pump(tester);

      expect(find.text('NOT APPROVED'), findsOneWidget);
      expect(find.text('Not approved this time'), findsOneWidget);
      expect(
        find.text("The link doesn't show that this account runs the club."),
        findsOneWidget,
      );

      await tester.tap(byId('${ScreenIds.verifiedStatus}.apply-again'));
      await tester.pumpAndSettle();

      expect(byId(form), findsOneWidget);
      expect(find.text('NOT APPROVED · 20 Nov 2026'), findsOneWidget);
      expect(
        find.text(
          'We run weekly screenings and discussions in Moda since 2017.',
        ),
        findsOneWidget,
      );
      expect(find.text('https://modafilmclub.org'), findsOneWidget);
    },
  );

  testWidgets(
    'a removed blue tick says what changes and offers to apply again',
    (tester) async {
      await FakeApi({_me: me(application(status: 'revoked'))}).pump(tester);

      expect(find.text('TICK REMOVED'), findsOneWidget);
      expect(find.text('Your blue tick was removed'), findsOneWidget);
      expect(
        find.text(
          "Your account isn't verified any more, so you can't create new public rooms. Private rooms work as before.",
        ),
        findsOneWidget,
      );
      expect(byId('${ScreenIds.verifiedStatus}.apply-again'), findsOneWidget);
    },
  );

  testWidgets("a removed blue tick shows the admin's reason", (tester) async {
    await FakeApi({
      _me: me(
        application(
          status: 'revoked',
          decidedAt: '2026-11-14T10:00:00Z',
          revokedAt: '2026-12-01T10:00:00Z',
          revocationReason: 'The club website no longer links to this account.',
        ),
      ),
    }).pump(tester);

    expect(find.text('REASON'), findsOneWidget);
    expect(
      find.text('The club website no longer links to this account.'),
      findsOneWidget,
    );
  });

  testWidgets('a conflict reads the status again (already pending, 409)', (
    tester,
  ) async {
    Map<String, Object?>? current;
    final api = FakeApi({
      _me: () => json(200, {'application': current}),
      _apply: () {
        current = application();
        return apiError(409, 'conflict');
      },
    });
    await api.pump(tester);
    await openForm(tester);
    await fillForm(tester);

    await send(tester);

    expect(byId(ScreenIds.verifiedStatus), findsOneWidget);
    expect(find.text('Application sent'), findsOneWidget);
  });

  testWidgets('a failed send keeps the answers and says so', (tester) async {
    final api = FakeApi({
      _me: me(null),
      _apply: () => throw DioException.connectionError(
        requestOptions: RequestOptions(),
        reason: 'offline',
      ),
    });
    await api.pump(tester);
    await openForm(tester);
    await fillForm(tester);

    await send(tester);

    expect(byId('$form.error'), findsOneWidget);
    expect(find.text("Couldn't send your application"), findsOneWidget);
    expect(
      find.text('Your answers are kept. Check your connection and try again.'),
      findsOneWidget,
    );
    expect(find.text('https://example-cinema.org'), findsOneWidget);
  });

  testWidgets('a refusal from the server shows its message (429)', (
    tester,
  ) async {
    final api = FakeApi({
      _me: me(null),
      _apply: () => apiError(
        429,
        'rate_limited',
        'Too many applications today. Try again tomorrow.',
      ),
    });
    await api.pump(tester);
    await openForm(tester);
    await fillForm(tester);

    await send(tester);

    expect(
      find.text('Too many applications today. Try again tomorrow.'),
      findsOneWidget,
    );
  });

  testWidgets('a failed status read says so', (tester) async {
    await FakeApi({_me: () => apiError(500, 'internal')}).pump(tester);

    expect(
      find.text('Something went wrong. Please try again in a moment.'),
      findsOneWidget,
    );
  });
}
