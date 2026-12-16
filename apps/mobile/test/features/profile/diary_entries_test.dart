import 'package:flutter_test/flutter_test.dart';

import 'harness.dart';

const _lobbyOfAda = 'GET /api/profiles/ada';
const _shelvesOfAda = 'GET /api/profiles/ada/shelves';
const _diaryOfAda = 'GET /api/profiles/ada/diary';
const _watchlistOfAda = 'GET /api/profiles/ada/watchlist';
const _removeFallenLeaves = 'DELETE /api/watchlist/986280';

/// Opens ada's cinema as [viewer].
Future<FakeApi> _open(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes, {
  String viewer = 'ada',
}) async {
  final api = FakeApi({
    'GET /api/auth/me': [ok(me(viewer))],
    _lobbyOfAda: [ok(lobby())],
    _shelvesOfAda: [ok(shelves([]))],
    ...routes,
  });
  await pumpAt(tester, '/u/ada', api);
  return api;
}

void main() {
  group('the way into the yearly statistics (FR-08.9, FR-01.20)', () {
    testWidgets('the own cinema offers the year in film on the web', (
      tester,
    ) async {
      await _open(tester, {});

      expect(byId('M-PROFILE-02.year-in-film'), findsOneWidget);
      expect(find.text('Your year in film'), findsOneWidget);
      expect(find.text('Opens in browser'), findsOneWidget);
    });

    testWidgets('a visited cinema has no statistics card', (tester) async {
      await _open(tester, {}, viewer: 'deniz');

      expect(byId('M-PROFILE-01'), findsOneWidget);
      expect(byId('M-PROFILE-01.year-in-film'), findsNothing);
      expect(find.text('Your year in film'), findsNothing);
    });
  });

  group('the way into the diary (FR-08.5, M-DIARY-04)', () {
    for (final viewer in ['ada', 'deniz']) {
      testWidgets('the Diary tab opens the diary screen ($viewer)', (
        tester,
      ) async {
        final screen = viewer == 'ada' ? 'M-PROFILE-02' : 'M-PROFILE-01';
        final api = await _open(tester, {
          _diaryOfAda: [ok(diaryPage([]))],
        }, viewer: viewer);
        await tapIn(tester, '$screen.tab-diary');

        await tapIn(tester, '$screen.open-diary');
        expect(find.text('Diary of ada'), findsOneWidget);

        // Back on the cinema, the tab reads the diary again (a log may have changed it).
        final reads = api.requests.where((r) => r.startsWith(_diaryOfAda));
        expect(reads, hasLength(1));
        await tester.pageBack();
        await settle(tester);
        expect(
          api.requests.where((r) => r.startsWith(_diaryOfAda)),
          hasLength(2),
        );
      });
    }
  });

  testWidgets('UI-074: the owner reads their own spoiler review unveiled', (
    tester,
  ) async {
    await _open(tester, {
      _diaryOfAda: [
        ok(
          diaryPage([
            entry(
              'e-1',
              winterSleep,
              review: {'id': 'r-1', 'text': 'The cave scene.', 'spoiler': true},
            ),
          ]),
        ),
      ],
    });
    await tapIn(tester, 'M-PROFILE-02.tab-diary');

    expect(find.text('The cave scene.'), findsOneWidget);
    expect(find.text('Contains spoilers'), findsNothing);
  });

  group('the watchlist in the cinema (FR-08.6, M-DIARY-05)', () {
    testWidgets('the owner removes a film and the list is read again', (
      tester,
    ) async {
      final api = await _open(tester, {
        _watchlistOfAda: [
          ok(filmsPage([fallenLeaves])),
          ok(filmsPage([])),
        ],
        _removeFallenLeaves: [noContent()],
      });
      await tapIn(tester, 'M-PROFILE-02.tab-watchlist');

      expect(
        find.bySemanticsLabel('Remove from watchlist: Fallen Leaves'),
        findsOneWidget,
      );
      await tapIn(tester, 'M-PROFILE-02.watchlist-986280.remove');

      expect(api.requests, contains(_removeFallenLeaves));
      expect(find.text('Removed from your watchlist'), findsOneWidget);
      expect(find.text('Add films you want to watch'), findsOneWidget);
    });

    testWidgets('a refused removal keeps the film and says why', (
      tester,
    ) async {
      await _open(tester, {
        _watchlistOfAda: [
          ok(filmsPage([fallenLeaves])),
        ],
        _removeFallenLeaves: [
          refused(429, 'rate_limited', 'Too many requests.'),
        ],
      });
      await tapIn(tester, 'M-PROFILE-02.tab-watchlist');
      await tapIn(tester, 'M-PROFILE-02.watchlist-986280.remove');

      expect(
        find.text('Too many changes at once. Wait a moment and try again.'),
        findsOneWidget,
      );
      expect(byId('M-PROFILE-02.watchlist-986280'), findsOneWidget);
    });

    testWidgets('a visitor cannot remove films', (tester) async {
      await _open(tester, {
        _watchlistOfAda: [
          ok(filmsPage([fallenLeaves])),
        ],
      }, viewer: 'deniz');
      await tapIn(tester, 'M-PROFILE-01.tab-watchlist');

      expect(byId('M-PROFILE-01.watchlist-986280'), findsOneWidget);
      expect(byId('M-PROFILE-01.watchlist-986280.remove'), findsNothing);
      expect(find.text('Remove'), findsNothing);
    });
  });
}
