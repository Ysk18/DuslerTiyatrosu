import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../support/app.dart';
import '../../support/photo.dart';
import 'fixtures.dart';

const _id = ScreenIds.twins;

void main() {
  group('M-TWINS-02 film twins', () {
    testWidgets('signed out, the twins go to Welcome', (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: (request) => apiError(401, 'unauthorized'),
      );
      await app.go(tester, Paths.twins());
      expect(byId(ScreenIds.welcome), findsOneWidget);
      expect(byId(_id), findsNothing);
    });

    testWidgets('the twins: each with its match and relation', (tester) async {
      await openSocial(tester, Paths.twins(), (_) => twinsAnswers());
      expect(byId(_id), findsOneWidget);
      expect(byId('$_id.tab.twins'), findsOneWidget);
      expect(byId('$_id.twin'), findsNWidgets(3));
      expect(findText('deniz'), findsOneWidget);
      expect(findText('87%'), findsOneWidget);
      expect(byId('C-RELATION-BUTTON.send'), findsOneWidget);
      expect(byId('C-RELATION-BUTTON.message'), findsOneWidget);
      expect(byId('C-RELATION-BUTTON.accept'), findsOneWidget);
    });

    testWidgets(
      'in a row Send request is quiet, only Accept is red (MOB-029)',
      (tester) async {
        await openSocial(
          tester,
          Paths.twins(),
          (_) => twinsAnswers(
            twins: twinList([
              twin(),
              twin(id: 'u-low', username: 'lowmatch', percent: 4, shared: 0),
            ]),
          ),
        );
        expect(findText('lowmatch'), findsOneWidget);
        final sends = byId('C-RELATION-BUTTON.send');
        expect(sends, findsNWidgets(2));
        Color? fill(int index) => tester
            .widget<IconButton>(
              find.descendant(
                of: sends.at(index),
                matching: find.byType(IconButton),
              ),
            )
            .style
            ?.backgroundColor
            ?.resolve({});
        final colors = Theme.of(tester.element(sends.first))
            .extension<SolarisColors>()!;
        expect(fill(0), isNot(colors.accentFill));
        expect(fill(1), isNot(colors.accentFill));
      },
    );

    testWidgets('sending a request, then withdrawing it after asking', (
      tester,
    ) async {
      final app = await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...twinsAnswers(),
          'POST /api/matches/requests': {'outcome': 'requested'},
          'DELETE /api/matches/requests/$deniz': noContent(),
        },
      );
      await tapOn(tester, byId('C-RELATION-BUTTON.send'));
      final sent = app
          .to('/api/matches/requests')
          .where((request) => request.method == 'POST');
      expect(TestApp.body(sent.single), {'user_id': deniz});
      await tapOn(tester, byId('C-RELATION-BUTTON.withdraw'));
      expect(byId('$_id.withdraw-confirmation'), findsOneWidget);
      expect(findText('Withdraw your request?'), findsOneWidget);
      await tapOn(tester, byId('$_id.withdraw-confirmation.confirm'));
      expect(app.to('/api/matches/requests/$deniz').single.method, 'DELETE');
      expect(byId('C-RELATION-BUTTON.withdraw'), findsNothing);
    });

    testWidgets('Keep request changes nothing', (tester) async {
      final app = await openSocial(
        tester,
        Paths.twins(),
        (_) => twinsAnswers(twins: twinList([twin(relation: 'request_sent')])),
      );
      await tapOn(tester, byId('C-RELATION-BUTTON.withdraw'));
      await tapOn(tester, byId('$_id.withdraw-confirmation.keep'));
      expect(app.to('/api/matches/requests/$deniz'), isEmpty);
      expect(byId('C-RELATION-BUTTON.withdraw'), findsOneWidget);
    });

    // #431 (FR-07.4): a twin's photo by its photo_version, else the initials.
    testWidgets('a twin row and the matched moment show the photo, else the '
        'initials', (tester) async {
      final withPhoto = twin();
      (withPhoto['user']! as Map<String, Object?>)['photo_version'] = 'v1';
      final app = await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...twinsAnswers(
            twins: twinList([
              withPhoto,
              twin(id: 'u-selin', username: 'selin', percent: 70),
            ]),
          ),
          'GET /api/profiles/deniz/photo': photoAnswer(),
          'POST /api/matches/requests': {'outcome': 'matched'},
        },
      );
      await tester.pumpAndSettle();
      final rows = byId('$_id.twin');
      Finder imageIn(Finder of) =>
          find.descendant(of: of, matching: find.byType(Image));
      final asked = app.to('/api/profiles/deniz/photo');
      expect(asked, isNotEmpty);
      expect(asked.first.queryParameters['v'], 'v1');
      expect(imageIn(rows.at(0)), findsOneWidget);
      expect(imageIn(rows.at(1)), findsNothing);
      expect(app.to('/api/profiles/selin/photo'), isEmpty);

      await tapOn(tester, byId('C-RELATION-BUTTON.send').first);
      expect(imageIn(byId('$_id.matched')), findsOneWidget);
    });

    testWidgets('a request that matches at once shows the matched moment', (
      tester,
    ) async {
      await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...twinsAnswers(),
          'POST /api/matches/requests': {'outcome': 'matched'},
        },
      );
      await tapOn(tester, byId('C-RELATION-BUTTON.send'));
      expect(byId('$_id.matched'), findsOneWidget);
      expect(findText("You're matched with deniz"), findsOneWidget);
      expect(byId('$_id.matched.message'), findsOneWidget);
      expect(byId('$_id.matched.visit'), findsOneWidget);
    });

    testWidgets('Message opens the conversation, also when it is new (201)', (
      tester,
    ) async {
      await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...twinsAnswers(),
          'POST /api/conversations': json(200, {
            'room': 'room-9',
            'kind': 'direct',
            'role': 'member',
            'created': true,
          }),
        },
      );
      await tapOn(tester, byId('C-RELATION-BUTTON.message'));
      expect(byId(_id), findsNothing);
    });

    testWidgets('too few ratings: rate popular films to find twins', (
      tester,
    ) async {
      final app = await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...twinsAnswers(
            twins: {
              'status': 'too_few_ratings',
              'ratings_needed': 7,
              'twins': <Object>[],
            },
          ),
          'GET /api/recommendations/for-you': forYou(),
          'PUT /api/ratings/496243': noContent(),
        },
      );
      expect(byId('$_id.not-enough-ratings'), findsOneWidget);
      expect(
        findText('Rate 7 more films to find your film twins'),
        findsOneWidget,
      );
      expect(findText('3 / 10 rated'), findsOneWidget);
      await tapOn(tester, byId('$_id.rate.496243'));
      expect(byId('$_id.quick-rate'), findsOneWidget);
      await tapOn(tester, byId('$_id.quick-rate.stars.star-4'));
      expect(app.to('/api/ratings/496243'), isNotEmpty);
    });

    testWidgets('a failed load offers Try again', (tester) async {
      var failing = true;
      await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...twinsAnswers(),
          'GET /api/matches/twins': (_) =>
              failing ? apiError(500, 'internal') : json(200, twinList()),
        },
      );
      failing = false;
      await tapOn(tester, find.text('Try again'));
      expect(byId('$_id.twin'), findsNWidgets(3));
    });

    testWidgets('a long username stays on its row', (tester) async {
      final long = 'a' * 44;
      await openSocial(
        tester,
        Paths.twins(),
        (_) => twinsAnswers(twins: twinList([twin(username: long)])),
      );
      expect(tester.takeException(), isNull);
      expect(byId('$_id.twin'), findsOneWidget);
    });
  });

  group('M-TWINS-02 requests and matches', () {
    testWidgets('Decline asks first, then declines', (tester) async {
      final app = await openSocial(
        tester,
        Paths.twins('requests'),
        (_) => {
          ...twinsAnswers(),
          'POST /api/matches/requests/$mert/decline': noContent(),
          'GET /api/notifications': page([]),
        },
      );
      expect(findText('mert'), findsOneWidget);
      await tapOn(tester, byId('C-RELATION-BUTTON.decline'));
      expect(byId('$_id.decline-confirmation'), findsOneWidget);
      expect(findText("Decline mert's request?"), findsOneWidget);
      await tapOn(tester, byId('$_id.decline-confirmation.confirm'));
      expect(app.to('/api/matches/requests/$mert/decline'), hasLength(1));
      expect(findText('mert'), findsNothing);
    });

    testWidgets('a request withdrawn in the meantime: a toast, and the lists '
        'are read again (UI-182)', (tester) async {
      var withdrawn = false;
      final app = await openSocial(tester, Paths.twins('requests'), (request) {
        if (request.path == '/api/matches/requests/$mert/approve') {
          withdrawn = true;
          return {
            'POST /api/matches/requests/$mert/approve': apiError(
              404,
              'not_found',
            ),
          };
        }
        return twinsAnswers(
          requestsAnswer: withdrawn ? requests(empty: true) : requests(),
        );
      });
      expect(findText('mert'), findsOneWidget);
      final loads = app.to('/api/matches/requests').length;

      await tapOn(tester, byId('C-RELATION-BUTTON.accept'));

      expect(findText('This request is no longer available.'), findsOneWidget);
      expect(findText('This request is no longer there.'), findsNothing);
      expect(findText('mert'), findsNothing);
      expect(app.to('/api/matches/requests').length, greaterThan(loads));
      expect(byId('$_id.no-requests'), findsOneWidget);
    });

    testWidgets('no requests', (tester) async {
      await openSocial(
        tester,
        Paths.twins('requests'),
        (_) => twinsAnswers(requestsAnswer: requests(empty: true)),
      );
      expect(byId('$_id.no-requests'), findsOneWidget);
      expect(
        findText('When someone sends you a match request, it shows up here.'),
        findsOneWidget,
      );
    });

    testWidgets('matches have Message', (tester) async {
      await openSocial(tester, Paths.twins('matches'), (_) => twinsAnswers());
      expect(findText('kadikoyfilmclub'), findsOneWidget);
      expect(byId('C-RELATION-BUTTON.message'), findsOneWidget);
    });
  });

  group('M-TWINS-01 twin detail', () {
    testWidgets('the sheet: match, Visit cinema, shared and unseen films', (
      tester,
    ) async {
      await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...twinsAnswers(),
          'GET /api/matches/twins/$deniz': twinDetail(),
          'GET /api/profiles/me/films/1001': {
            'logged': false,
            'on_watchlist': false,
            'rating': null,
          },
        },
      );
      await tapOn(tester, byId('$_id.twin').first);
      expect(byId(ScreenIds.twinDetail), findsOneWidget);
      expect(byId('${ScreenIds.twinDetail}.visit'), findsOneWidget);
      expect(findText('Past Lives'), findsWidgets);
      expect(findText('Cure'), findsOneWidget);
    });

    testWidgets(
      'Send request in the sheet turns into Request sent at once (RR-024)',
      (tester) async {
        await openSocial(
          tester,
          Paths.twins(),
          (_) => {
            ...twinsAnswers(),
            'GET /api/matches/twins/$deniz': twinDetail(),
            'GET /api/profiles/me/films/1001': {
              'logged': false,
              'on_watchlist': false,
              'rating': null,
            },
            'POST /api/matches/requests': {'outcome': 'requested'},
          },
        );
        await tapOn(tester, byId('$_id.twin').first);
        final sheet = byId(ScreenIds.twinDetail);
        final send = find.descendant(
          of: sheet,
          matching: byId('C-RELATION-BUTTON.send'),
        );
        expect(send, findsOneWidget);
        await tapOn(tester, send);
        expect(send, findsNothing);
        expect(
          find.descendant(
            of: sheet,
            matching: byId('C-RELATION-BUTTON.withdraw'),
          ),
          findsOneWidget,
        );
      },
    );

    testWidgets('a private diary shows no films', (tester) async {
      await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...twinsAnswers(),
          'GET /api/matches/twins/$deniz': twinDetail(hidden: true),
        },
      );
      await tapOn(tester, byId('$_id.twin').first);
      expect(findText('deniz keeps their films private.'), findsOneWidget);
    });

    testWidgets('a twin who is gone or hidden: Nothing here', (tester) async {
      await openSocial(tester, Paths.twins(), (_) => twinsAnswers());
      await tapOn(tester, byId('$_id.twin').first);
      expect(byId(ScreenIds.twinDetail), findsOneWidget);
      expect(findText('Nothing here'), findsOneWidget);
    });
  });

  group('backend gaps: names, account types and match percent', () {
    Map<String, Object?> named(
      String id,
      String username,
      String? displayName, {
      bool verified = false,
      String? accountType,
    }) => {
      ...user(id, username, verified: verified),
      'display_name': displayName,
      'account_type': accountType,
    };

    testWidgets(
      'a twin card shows the display name, "@username · …" and the type on '
      'the tick (BG-SOC-01, BG-SOC-02)',
      (tester) async {
        await openSocial(
          tester,
          Paths.twins(),
          (_) => twinsAnswers(
            twins: twinList([
              {
                ...twin(),
                'user': named(
                  deniz,
                  'deniz',
                  'Deniz Aydın',
                  verified: true,
                  accountType: 'critic',
                ),
              },
            ]),
          ),
        );
        expect(findText('Deniz Aydın'), findsOneWidget);
        expect(find.text('@deniz · 4 shared favorites'), findsOneWidget);
        expect(
          find.bySemanticsLabel(RegExp('Verified critic')),
          findsOneWidget,
        );
      },
    );

    testWidgets('requests and matches show the match percent the server sends '
        '(BG-SOC-04)', (tester) async {
      await openSocial(
        tester,
        Paths.twins('requests'),
        (_) => twinsAnswers(
          requestsAnswer: {
            'received': [
              {
                'user': named(mert, 'mert', 'Mert K.'),
                'sent_at': hoursAgo(2),
                'match_percent': 64,
              },
            ],
            'sent': <Object?>[],
          },
        ),
      );
      expect(findText('Mert K.'), findsOneWidget);
      expect(findText('64%'), findsOneWidget);
    });

    testWidgets('a match shows its percent and the club type (BG-SOC-04)', (
      tester,
    ) async {
      await openSocial(
        tester,
        Paths.twins('matches'),
        (_) => {
          ...twinsAnswers(),
          'GET /api/matches': {
            'matches': [
              {
                'user': named(
                  club,
                  'kadikoyfilmclub',
                  null,
                  verified: true,
                  accountType: 'film_club',
                ),
                'matched_at': hoursAgo(30),
                'match_percent': 72,
              },
            ],
          },
        },
      );
      expect(findText('72%'), findsOneWidget);
      expect(
        find.bySemanticsLabel(RegExp('Verified film club')),
        findsOneWidget,
      );
    });

    testWidgets(
      'the twin sheet: display name, @username and "You both rated 23 films; '
      'you agree on most of them." (BG-SOC-02, BG-SOC-03)',
      (tester) async {
        await openSocial(
          tester,
          Paths.twins(),
          (_) => {
            ...twinsAnswers(),
            'GET /api/matches/twins/$deniz': {
              ...twinDetail(),
              'user': named(
                deniz,
                'deniz',
                'Deniz Aydın',
                verified: true,
                accountType: 'festival',
              ),
              'both_rated': 23,
              'agreed': 15,
            },
            'GET /api/profiles/me/films/1001': {
              'logged': false,
              'on_watchlist': false,
              'rating': null,
            },
          },
        );
        await tapOn(tester, byId('$_id.twin').first);
        final sheet = byId(ScreenIds.twinDetail);
        expect(
          find.descendant(of: sheet, matching: findText('Deniz Aydın')),
          findsOneWidget,
        );
        expect(
          find.text('You both rated 23 films; you agree on most of them.'),
          findsOneWidget,
        );
        expect(
          find.descendant(
            of: sheet,
            matching: find.bySemanticsLabel(RegExp('Verified festival')),
          ),
          findsOneWidget,
        );
      },
    );

    testWidgets('agreeing on half or fewer leaves the second half out', (
      tester,
    ) async {
      await openSocial(
        tester,
        Paths.twins(),
        (_) => {
          ...twinsAnswers(),
          'GET /api/matches/twins/$deniz': {
            ...twinDetail(),
            'both_rated': 1,
            'agreed': 0,
          },
          'GET /api/profiles/me/films/1001': {
            'logged': false,
            'on_watchlist': false,
            'rating': null,
          },
        },
      );
      await tapOn(tester, byId('$_id.twin').first);
      expect(find.text('You both rated 1 film.'), findsOneWidget);
    });
  });
}
