import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/twins/twins_screen.dart';

import '../../core/api/fake_http.dart';
import 'fake_matches_api.dart';

Finder byId(String id) => find.byKey(ValueKey(id));

Future<void> openTab(WidgetTester tester, String tab) async {
  await tester.tap(byId('${ScreenIds.twins}.tab.$tab'));
  await tester.pumpAndSettle();
}

/// A private conversation, as `POST /api/conversations` answers.
const conversation = {
  'created': false,
  'room': 'r-1',
  'kind': 'direct',
  'role': 'member',
};

void main() {
  testWidgets('asks for more ratings before twins can be found', (
    tester,
  ) async {
    final api = FakeMatchesApi(
      lists(
        twins: {'status': 'too_few_ratings', 'ratings_needed': 3, 'twins': []},
      ),
    );
    await api.pump(tester, const TwinsScreen());

    expect(byId(ScreenIds.twins), findsOneWidget);
    expect(
      find.text('Rate 3 more films to find your film twins'),
      findsOneWidget,
    );
  });

  testWidgets('lists twins with their match and shared favorites', (
    tester,
  ) async {
    final api = FakeMatchesApi(
      lists(
        twins: twinList([
          twin('deniz', percent: 87, favorites: [film(1, 'Aftersun', 2022)]),
          twin('ada', percent: 64),
        ]),
      ),
    );
    await api.pump(tester, const TwinsScreen());

    expect(find.text('deniz'), findsOneWidget);
    expect(find.text('87'), findsOneWidget);
    expect(find.text('1 shared favorite'), findsOneWidget);
    expect(find.text('ada'), findsOneWidget);
    expect(find.text('No shared favorites yet'), findsOneWidget);
  });

  testWidgets('sends a match request and shows it as sent', (tester) async {
    final routes = lists(twins: twinList([twin('deniz')]));
    String? body;
    routes['POST /api/matches/requests'] = (request) {
      body = request.data as String;
      return {'outcome': 'requested'};
    };
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());

    await tester.tap(byId('C-RELATION-BUTTON.send'));
    await tester.pumpAndSettle();

    expect(jsonDecode(body!), {'user_id': 'u-deniz'});
    expect(find.text('Request sent'), findsOneWidget);
  });

  testWidgets('a request to someone who already asked makes a match', (
    tester,
  ) async {
    final routes = lists(twins: twinList([twin('deniz')]));
    routes['POST /api/matches/requests'] = (_) => {'outcome': 'matched'};
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());

    await tester.tap(byId('C-RELATION-BUTTON.send'));
    await tester.pumpAndSettle();

    expect(find.text("You're matched with deniz"), findsOneWidget);
  });

  testWidgets('says why a request failed', (tester) async {
    final routes = lists(twins: twinList([twin('deniz')]));
    routes['POST /api/matches/requests'] = (_) =>
        apiError(429, 'rate_limited', 'Too many requests.');
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());

    await tester.tap(byId('C-RELATION-BUTTON.send'));
    await tester.pumpAndSettle();

    expect(
      find.text("You've sent a lot of match requests today. Try again later."),
      findsOneWidget,
    );
  });

  testWidgets('after a conflict the twin row catches up with the lists (409)', (
    tester,
  ) async {
    // Matched with deniz on the web; the twin list here was read before that.
    final routes = lists(twins: twinList([twin('deniz')]));
    var matched = matchList([]);
    routes['GET /api/matches'] = (_) => matched;
    routes['POST /api/matches/requests'] = (_) {
      matched = matchList(['deniz']);
      return apiError(409, 'conflict', 'Already matched.');
    };
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());

    await tester.tap(byId('C-RELATION-BUTTON.send'));
    await tester.pumpAndSettle();

    expect(byId('C-RELATION-BUTTON.message'), findsOneWidget);
    expect(byId('C-RELATION-BUTTON.send'), findsNothing);
  });

  testWidgets('a request withdrawn elsewhere shows as none after a reload', (
    tester,
  ) async {
    // deniz's request to us was withdrawn on the web; cem's request is new.
    final routes = lists(
      twins: twinList([
        twin('deniz', relation: 'request_received'),
        twin('cem'),
      ]),
      requestLists: requests(received: ['deniz']),
    );
    routes['POST /api/matches/requests'] = (_) {
      routes['GET /api/matches/requests'] = (_) => requests(sent: ['cem']);
      return {'outcome': 'requested'};
    };
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());

    await tester.tap(byId('C-RELATION-BUTTON.send'));
    await tester.pumpAndSettle();

    final denizRow = find.byKey(const ValueKey('twin-u-deniz'));
    expect(
      find.descendant(of: denizRow, matching: byId('C-RELATION-BUTTON.send')),
      findsOneWidget,
    );
    expect(
      find.descendant(of: denizRow, matching: byId('C-RELATION-BUTTON.accept')),
      findsNothing,
    );
  });

  testWidgets('withdrawing a request asks first', (tester) async {
    final routes = lists(
      twins: twinList([twin('deniz', relation: 'request_sent')]),
    );
    routes['DELETE /api/matches/requests/u-deniz'] = (_) => null;
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());

    await tester.tap(byId('C-RELATION-BUTTON.withdraw'));
    await tester.pumpAndSettle();
    expect(find.text('Withdraw your request?'), findsOneWidget);
    expect(
      find.text("deniz won't be told. You can send a new request any time."),
      findsOneWidget,
    );

    await tester.tap(byId('${ScreenIds.twins}.withdraw-confirmation.keep'));
    await tester.pumpAndSettle();
    expect(api.calls, isNot(contains('DELETE /api/matches/requests/u-deniz')));

    await tester.tap(byId('C-RELATION-BUTTON.withdraw'));
    await tester.pumpAndSettle();
    await tester.tap(byId('${ScreenIds.twins}.withdraw-confirmation.confirm'));
    await tester.pumpAndSettle();
    expect(api.calls, contains('DELETE /api/matches/requests/u-deniz'));
    expect(find.text('Send request'), findsOneWidget);
  });

  testWidgets('the Requests tab shows received and sent requests', (
    tester,
  ) async {
    final api = FakeMatchesApi(
      lists(
        requestLists: requests(received: ['cem'], sent: ['ece']),
      ),
    );
    await api.pump(tester, const TwinsScreen());
    await openTab(tester, 'requests');

    expect(find.text('Received'), findsOneWidget);
    expect(find.text('cem'), findsOneWidget);
    expect(byId('C-RELATION-BUTTON.accept'), findsOneWidget);
    expect(find.text('Sent'), findsOneWidget);
    expect(find.text('ece'), findsOneWidget);
  });

  testWidgets('accepting a request makes a match', (tester) async {
    final routes = lists(requestLists: requests(received: ['cem']));
    routes['POST /api/matches/requests/u-cem/approve'] = (_) => null;
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());
    await openTab(tester, 'requests');

    await tester.tap(byId('C-RELATION-BUTTON.accept'));
    await tester.pumpAndSettle();

    expect(api.calls, contains('POST /api/matches/requests/u-cem/approve'));
    expect(find.text("You're matched with cem"), findsOneWidget);
  });

  testWidgets('declining a request asks first', (tester) async {
    final routes = lists(requestLists: requests(received: ['cem']));
    routes['POST /api/matches/requests/u-cem/decline'] = (_) => null;
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());
    await openTab(tester, 'requests');

    await tester.tap(byId('C-RELATION-BUTTON.decline'));
    await tester.pumpAndSettle();
    expect(find.text("Decline cem's request?"), findsOneWidget);

    await tester.tap(byId('${ScreenIds.twins}.decline-confirmation.confirm'));
    await tester.pumpAndSettle();
    expect(api.calls, contains('POST /api/matches/requests/u-cem/decline'));
  });

  testWidgets('says when there are no requests', (tester) async {
    final api = FakeMatchesApi(lists());
    await api.pump(tester, const TwinsScreen());
    await openTab(tester, 'requests');

    expect(
      find.text('When someone sends you a match request, it shows up here.'),
      findsOneWidget,
    );
  });

  testWidgets('the Matches tab lists matches, each with Message', (
    tester,
  ) async {
    final api = FakeMatchesApi(lists(matches: matchList(['ada'])));
    await api.pump(tester, const TwinsScreen());
    await openTab(tester, 'matches');

    expect(find.text('ada'), findsOneWidget);
    expect(byId('C-RELATION-BUTTON.message'), findsOneWidget);
    expect(find.bySemanticsLabel('Message ada'), findsOneWidget);
  });

  testWidgets('Message opens the private conversation with the match', (
    tester,
  ) async {
    final routes = lists(matches: matchList(['ada']));
    String? body;
    routes['POST /api/conversations'] = (request) {
      body = request.data as String;
      return conversation;
    };
    final api = FakeMatchesApi(routes);
    await api.pumpRouted(tester, const TwinsScreen());
    await openTab(tester, 'matches');

    await tester.tap(byId('C-RELATION-BUTTON.message'));
    await tester.pumpAndSettle();

    expect(jsonDecode(body!), {'user_id': 'u-ada'});
    expect(find.text('room r-1'), findsOneWidget);
  });

  testWidgets('Message says why the conversation could not be opened', (
    tester,
  ) async {
    final routes = lists(matches: matchList(['ada']));
    routes['POST /api/conversations'] = (_) => apiError(
      409,
      'conflict',
      "A private conversation can't be opened while one of you is in 100 rooms.",
    );
    final api = FakeMatchesApi(routes);
    await api.pumpRouted(tester, const TwinsScreen());
    await openTab(tester, 'matches');

    await tester.tap(byId('C-RELATION-BUTTON.message'));
    await tester.pumpAndSettle();

    expect(
      find.text(
        "A private conversation can't be opened while one of you is in 100 rooms.",
      ),
      findsOneWidget,
    );
    expect(find.text('room r-1'), findsNothing);
  });

  testWidgets('the matched moment opens the conversation', (tester) async {
    final routes = lists(requestLists: requests(received: ['cem']));
    routes['POST /api/matches/requests/u-cem/approve'] = (_) => null;
    routes['POST /api/conversations'] = (_) => conversation;
    final api = FakeMatchesApi(routes);
    await api.pumpRouted(tester, const TwinsScreen());
    await openTab(tester, 'requests');

    await tester.tap(byId('C-RELATION-BUTTON.accept'));
    await tester.pumpAndSettle();
    await tester.tap(
      byId('${ScreenIds.twins}.accepted-matched-moment.message'),
    );
    await tester.pumpAndSettle();

    expect(api.calls, contains('POST /api/conversations'));
    expect(find.text('room r-1'), findsOneWidget);
  });

  testWidgets('after Accept, a failed Message from the moment is still read', (
    tester,
  ) async {
    // The Requests tab reloads on the match and the accepted row leaves "Received", so the
    // text is a toast as well as on the row.
    final routes = lists(requestLists: requests(received: ['cem']));
    var reads = 0;
    routes['GET /api/matches/requests'] = (_) =>
        reads++ == 0 ? requests(received: ['cem']) : requests();
    routes['POST /api/matches/requests/u-cem/approve'] = (_) => null;
    routes['POST /api/conversations'] = (_) =>
        apiError(404, 'not_found', 'Not found.');
    final api = FakeMatchesApi(routes);
    await api.pumpRouted(tester, const TwinsScreen());
    await openTab(tester, 'requests');

    await tester.tap(byId('C-RELATION-BUTTON.accept'));
    await tester.pumpAndSettle();
    await tester.tap(
      byId('${ScreenIds.twins}.accepted-matched-moment.message'),
    );
    await tester.pumpAndSettle();

    expect(reads, 2);
    expect(byId('C-RELATION-BUTTON.accept'), findsNothing);
    expect(find.text("This person isn't available."), findsOneWidget);
    expect(find.text('room r-1'), findsNothing);
  });

  testWidgets('the matched moment can visit their cinema', (tester) async {
    final routes = lists(requestLists: requests(received: ['cem']));
    routes['POST /api/matches/requests/u-cem/approve'] = (_) => null;
    final api = FakeMatchesApi(routes);
    await api.pumpRouted(tester, const TwinsScreen());
    await openTab(tester, 'requests');

    await tester.tap(byId('C-RELATION-BUTTON.accept'));
    await tester.pumpAndSettle();
    await tester.tap(
      byId('${ScreenIds.twins}.accepted-matched-moment.visit-cinema'),
    );
    await tester.pumpAndSettle();

    expect(find.text('cinema cem'), findsOneWidget);
    expect(api.calls, isNot(contains('POST /api/conversations')));
  });

  testWidgets('a notification opens the Requests tab directly', (tester) async {
    final api = FakeMatchesApi(
      lists(requestLists: requests(received: ['cem'])),
    );
    await api.pump(tester, const TwinsScreen(initialTab: TwinsTab.requests));

    expect(find.text('Received'), findsOneWidget);
    expect(find.text('cem'), findsOneWidget);
  });

  testWidgets('a notification opens the Matches tab directly', (tester) async {
    final api = FakeMatchesApi(lists());
    await api.pump(tester, const TwinsScreen(initialTab: TwinsTab.matches));

    expect(find.text("You don't have any matches yet."), findsOneWidget);
  });

  test('the tab comes from the address, like on the web', () {
    expect(TwinsTab.fromQuery('requests'), TwinsTab.requests);
    expect(TwinsTab.fromQuery('matches'), TwinsTab.matches);
    expect(TwinsTab.fromQuery(null), TwinsTab.twins);
    expect(TwinsTab.fromQuery('anything'), TwinsTab.twins);
  });

  testWidgets('says when there are no matches', (tester) async {
    final api = FakeMatchesApi(lists());
    await api.pump(tester, const TwinsScreen());
    await openTab(tester, 'matches');

    expect(find.text("You don't have any matches yet."), findsOneWidget);
  });

  testWidgets('a twin opens their detail with the films', (tester) async {
    final routes = lists(twins: twinList([twin('deniz', percent: 87)]));
    routes['GET /api/matches/twins/u-deniz'] = (_) => {
      'user': user('deniz'),
      'match_percent': 87,
      'relation': 'none',
      'shared_favorites': [film(1, 'Aftersun', 2022)],
      'loved_unseen': [film(2, 'Past Lives', 2023)],
      'films_hidden': false,
    };
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());

    await tester.tap(find.text('deniz'));
    await tester.pumpAndSettle();

    expect(byId(ScreenIds.twinDetail), findsOneWidget);
    // UI-030: poster strips, as on Home, with the title under each poster.
    expect(find.text('SHARED FAVORITES'), findsOneWidget);
    expect(byId('${ScreenIds.twinDetail}.shared-favorites.1'), findsOneWidget);
    expect(find.text('Aftersun'), findsWidgets);
    expect(find.text("THEY LOVED, YOU HAVEN'T SEEN"), findsOneWidget);
    expect(byId('${ScreenIds.twinDetail}.loved-unseen.2'), findsOneWidget);
    expect(find.text('Past Lives'), findsWidgets);
  });

  testWidgets('a private diary keeps the detail films hidden', (tester) async {
    final routes = lists(twins: twinList([twin('deniz')]));
    routes['GET /api/matches/twins/u-deniz'] = (_) => {
      'user': user('deniz'),
      'match_percent': 80,
      'relation': 'none',
      'shared_favorites': <Object?>[],
      'loved_unseen': <Object?>[],
      'films_hidden': true,
    };
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());

    await tester.tap(find.text('deniz'));
    await tester.pumpAndSettle();

    expect(
      find.text(
        "deniz keeps their diary private, so their films aren't shown.",
      ),
      findsOneWidget,
    );
    expect(find.text('Shared favorites'), findsNothing);
  });

  testWidgets('a failed list says so', (tester) async {
    final routes = lists();
    routes['GET /api/matches/twins'] = (_) => apiError(500, 'internal');
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen());

    expect(
      find.text('Something went wrong. Please try again in a moment.'),
      findsOneWidget,
    );
  });

  // UI-029: every person leads to their cinema (screen map: M-TWINS-01/02 go to M-PROFILE-01).

  testWidgets('a person on Requests or Matches opens their cinema', (
    tester,
  ) async {
    for (final (tab, name, lists_) in [
      ('requests', 'ada', lists(requestLists: requests(received: ['ada']))),
      ('requests', 'cem', lists(requestLists: requests(sent: ['cem']))),
      ('matches', 'deniz', lists(matches: matchList(['deniz']))),
    ]) {
      final api = FakeMatchesApi(lists_);
      await api.pumpRouted(tester, const TwinsScreen());
      await openTab(tester, tab);

      await tester.tap(byId('${ScreenIds.twins}.person.u-$name'));
      await tester.pumpAndSettle();

      expect(find.text('cinema $name'), findsOneWidget, reason: '$tab $name');
      await tester.pumpWidget(const SizedBox());
    }
  });

  testWidgets("the twin detail opens the twin's cinema", (tester) async {
    final routes = lists(twins: twinList([twin('deniz')]));
    routes['GET /api/matches/twins/u-deniz'] = (_) => {
      'user': user('deniz'),
      'match_percent': 87,
      'relation': 'none',
      'shared_favorites': <Object?>[],
      'loved_unseen': <Object?>[],
      'films_hidden': false,
    };
    final api = FakeMatchesApi(routes);
    await api.pumpRouted(tester, const TwinsScreen());

    await tester.tap(find.text('deniz'));
    await tester.pumpAndSettle();
    await tester.tap(byId('${ScreenIds.twinDetail}.visit-cinema'));
    await tester.pumpAndSettle();

    expect(find.text('cinema deniz'), findsOneWidget);
  });

  testWidgets('a film in the twin detail opens its film page (UI-030)', (
    tester,
  ) async {
    final routes = lists(twins: twinList([twin('deniz')]));
    routes['GET /api/matches/twins/u-deniz'] = (_) => {
      'user': user('deniz'),
      'match_percent': 87,
      'relation': 'none',
      'shared_favorites': <Object?>[],
      'loved_unseen': [film(2, 'Past Lives', 2023)],
      'films_hidden': false,
    };
    final api = FakeMatchesApi(routes);
    await api.pumpRouted(tester, const TwinsScreen());

    await tester.tap(find.text('deniz'));
    await tester.pumpAndSettle();
    expect(
      find.text('None yet.'),
      findsOneWidget,
      reason: 'no shared favorites',
    );
    await tester.tap(byId('${ScreenIds.twinDetail}.loved-unseen.2'));
    await tester.pumpAndSettle();

    expect(find.text('film 2'), findsOneWidget);
  });

  // UI-182: the screen follows match events while it is open (live frames, FR-12.9).

  testWidgets('a request that arrives while the screen is open shows at once', (
    tester,
  ) async {
    final live = await FakeLive.start();
    final routes = lists(twins: twinList([twin('deniz')]));
    var asked = false;
    routes['GET /api/matches/requests'] = (_) =>
        asked ? requests(received: ['deniz']) : requests();
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen(), live: live.connection);
    expect(byId('C-RELATION-BUTTON.send'), findsOneWidget);

    asked = true;
    live.say('notification.created', noticeFrame('match_requested', 'deniz'));
    await tester.pumpAndSettle();

    expect(byId('C-RELATION-BUTTON.send'), findsNothing);
    expect(byId('C-RELATION-BUTTON.accept'), findsOneWidget);
    expect(find.bySemanticsLabel('Requests, 1 waiting'), findsOneWidget);
    await live.close(tester);
  });

  testWidgets('a request withdrawn while the screen is open leaves it', (
    tester,
  ) async {
    final live = await FakeLive.start();
    final routes = lists(requestLists: requests(received: ['cem']));
    var withdrawn = false;
    routes['GET /api/matches/requests'] = (_) =>
        withdrawn ? requests() : requests(received: ['cem']);
    final api = FakeMatchesApi(routes);
    await api.pump(tester, const TwinsScreen(), live: live.connection);
    await openTab(tester, 'requests');
    expect(byId('C-RELATION-BUTTON.accept'), findsOneWidget);

    withdrawn = true;
    live.say('notification.deleted', {
      'ids': ['n-match_requested-cem'],
      'unread': 0,
    });
    await tester.pumpAndSettle();

    expect(byId('C-RELATION-BUTTON.accept'), findsNothing);
    expect(byId('${ScreenIds.twins}.no-requests'), findsOneWidget);
    await live.close(tester);
  });

  testWidgets('frames about other things do not reload the lists', (
    tester,
  ) async {
    final live = await FakeLive.start();
    final api = FakeMatchesApi(lists(twins: twinList([twin('deniz')])));
    await api.pump(tester, const TwinsScreen(), live: live.connection);
    final before = api.calls.length;

    live.say('notification.created', noticeFrame('direct_message', 'deniz'));
    live.say('chat.message', {});
    await tester.pumpAndSettle();

    expect(api.calls.length, before);
    await live.close(tester);
  });

  for (final action in ['accept', 'decline']) {
    testWidgets('$action on a request that was withdrawn says so', (
      tester,
    ) async {
      final routes = lists(requestLists: requests(received: ['cem']));
      var reads = 0;
      routes['GET /api/matches/requests'] = (_) =>
          reads++ == 0 ? requests(received: ['cem']) : requests();
      final path = action == 'accept' ? 'approve' : 'decline';
      routes['POST /api/matches/requests/u-cem/$path'] = (_) =>
          apiError(404, 'not_found', 'Not found.');
      final api = FakeMatchesApi(routes);
      await api.pump(tester, const TwinsScreen());
      await openTab(tester, 'requests');

      await tester.tap(byId('C-RELATION-BUTTON.$action'));
      await tester.pumpAndSettle();
      if (action == 'decline') {
        await tester.tap(
          byId('${ScreenIds.twins}.decline-confirmation.confirm'),
        );
        await tester.pumpAndSettle();
      }

      expect(find.text('This request is no longer available.'), findsOneWidget);
      expect(find.text("This person isn't available."), findsNothing);
      expect(reads, 2, reason: 'the lists are read again');
      expect(byId('C-RELATION-BUTTON.accept'), findsNothing);
    });
  }
}
