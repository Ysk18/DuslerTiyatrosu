/// The screenings screens with the fields of the backend gaps contract
/// (`docs/backend-gaps/screenings.md`, `chat.md` BG-CHAT-06, `catalog.md` BG-CAT-11): each test
/// says which item and frame it pins. The contract placeholders answer the fields empty; these
/// tests give them as the owner's build will.
library;

import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart' as api;
import 'package:solaris/app/paths.dart';
import 'package:solaris/features/screenings/cards.dart';
import 'package:solaris/features/screenings/data.dart' show dayTime;

import '../../support/app.dart';
import '../../support/design.dart' show pumpWithRouter;
import '../../support/safety.dart' show tapId;

import 'fixtures.dart';

void main() {
  group('BG-CHAT-06 the other person of a conversation', () {
    testWidgets('M-NIGHT-02 for two names them from the room, without the '
        'members', (tester) async {
      final app = await openAt(tester, Paths.newNight(roomId), {
        'GET /api/rooms/$roomId': {...room(kind: 'direct'), 'other': deniz},
      });

      expect(find.text('With deniz'), findsOneWidget);
      expect(
        find.text('Only you and deniz can see and join this Movie Night.'),
        findsOneWidget,
      );
      expect(app.to('/api/rooms/$roomId/members'), isEmpty);
    });
  });

  const nightPath = '/api/movie-nights/$nightId';
  Map<String, Object?> scheduled({
    Map<String, Object?>? winner,
    String? decision,
    int? yes,
    List<String> finishedVoterIds = const [],
  }) => {
    ...night(
      state: 'scheduled',
      winner: winner ?? fallenLeaves,
      deadline: inHours(-2),
      startsAt: inHours(21.5),
      finishedVoterIds: finishedVoterIds,
    ),
    'decision': decision,
    'winner_yes': yes,
  };

  group('BG-SCR-03 per-participant "finished voting" marks', () {
    testWidgets('a mark beside each person who voted on every film, never '
        'what (M-NIGHT-05 people, UI-024)', (tester) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': scheduled(finishedVoterIds: ['u-deniz', 'u-ece']),
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      });

      expect(byId('M-NIGHT-05.people.deniz.voted'), findsOneWidget);
      expect(byId('M-NIGHT-05.people.ece.voted'), findsOneWidget);
      expect(byId('M-NIGHT-05.people.selin.voted'), findsNothing);
    });

    testWidgets('no ids (the contract placeholder) leaves only the count', (
      tester,
    ) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': scheduled(),
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      });

      expect(byId('M-NIGHT-05.people.deniz'), findsOneWidget);
      expect(byId('M-NIGHT-05.people.deniz.voted'), findsNothing);
    });
  });

  group('BG-SCR-04 the winner\'s yes count and how it won', () {
    testWidgets('votes: "The votes are in · 6 yes" (M-NIGHT-05)', (
      tester,
    ) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': scheduled(decision: 'votes', yes: 6),
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      });

      expect(findText('The votes are in · 6 yes'), findsOneWidget);
    });

    testWidgets('a pick never says "the votes are in" (UI-145)', (
      tester,
    ) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': scheduled(decision: 'pick', yes: 0),
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      });

      expect(findText('Picked after nobody said yes'), findsOneWidget);
      expect(find.textContaining('VOTES ARE IN'), findsNothing);
    });
  });

  group('BG-SCR-07 directors and platforms on ScreeningFilm', () {
    final mubi = {
      'key': 'mubi',
      'name': 'MUBI',
      'search_url': 'https://mubi.com/search?q=Winter%20Sleep',
      'kinds': ['stream'],
      'logo_path': null,
    };
    final ceylan = {'id': 4, 'name': 'Nuri Bilge Ceylan'};

    testWidgets('the swipe card says the director and where to watch '
        '(M-NIGHT-04.swipe-3-of-5, UI-021)', (tester) async {
      await openAt(tester, Paths.nightVote(nightId), {
        'GET $nightPath': night(
          candidates: [
            candidate(
              film(
                265180,
                'Winter Sleep',
                year: 2014,
                runtime: 196,
                directors: [ceylan],
                platforms: [mubi],
              ),
              source: 'added',
              addedBy: selin,
            ),
          ],
        ),
      });

      expect(find.textContaining('NURI BILGE CEYLAN'), findsOneWidget);
      expect(find.text('Added by @selin · on MUBI in Turkey'), findsOneWidget);
    });

    testWidgets('the result takes Where to watch from the night, without '
        'the film page (M-NIGHT-05)', (tester) async {
      final app = await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': scheduled(
          winner: film(
            986280,
            'Fallen Leaves',
            directors: [
              {'id': 1, 'name': 'Aki Kaurismäki'},
            ],
            platforms: [mubi],
          ),
        ),
      });

      expect(byId('M-NIGHT-05.platform-mubi'), findsOneWidget);
      expect(app.to('/api/films/986280'), isEmpty);
    });
  });

  group('BG-SCR-06 who cancelled, and an optional note', () {
    const eventPath = '/api/film-events/$eventId';
    final ece = {
      'id': '0193a5d2-0000-7000-8000-000000000001',
      'username': 'ece',
      'verified': false,
    };
    const note = 'Half of us are sick, next week!';

    testWidgets('the creator may add a note when cancelling (M-NIGHT-03)', (
      tester,
    ) async {
      final app = await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': {
          ...night(mine: me(canManage: true, canReport: false)),
          'created_by': ece,
          'created_by_name': 'ece',
        },
        'POST $nightPath/cancel': night(
          state: 'cancelled',
          cancelled: 'creator',
        ),
      });

      await tapId(tester, 'M-NIGHT-03.cancel');
      await tester.enterText(byId('M-NIGHT-03.cancel-dialog.note'), '  $note ');
      await tapId(tester, 'M-NIGHT-03.cancel-dialog.confirm');

      expect(TestApp.body(sentTo(app, 'POST', '$nightPath/cancel').single), {
        'note': note,
      });
    });

    testWidgets('a room moderator cancelling someone else\'s gets no note and '
        'sends {}', (tester) async {
      final app = await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': night(mine: me(canManage: true, canReport: false)),
        'POST $nightPath/cancel': night(
          state: 'cancelled',
          cancelled: 'room_moderator',
        ),
      });

      await tapId(tester, 'M-NIGHT-03.cancel');
      expect(byId('M-NIGHT-03.cancel-dialog.note'), findsNothing);
      await tapId(tester, 'M-NIGHT-03.cancel-dialog.confirm');

      expect(
        TestApp.body(sentTo(app, 'POST', '$nightPath/cancel').single),
        <String, Object?>{},
      );
    });

    testWidgets('a note the content filter refuses says so in the sheet', (
      tester,
    ) async {
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': {
          ...event(
            mine: attendance(going: true, canManage: true, canReport: false),
          ),
          'created_by': ece,
          'created_by_name': 'ece',
        },
        'POST $eventPath/cancel': apiError(
          422,
          'validation',
          'This text contains a word that is not allowed.',
        ),
      });

      await tapId(tester, 'M-EVENT-02.cancel');
      await tester.enterText(byId('M-EVENT-02.cancel-dialog.note'), 'bad');
      await tapId(tester, 'M-EVENT-02.cancel-dialog.confirm');

      expect(byId('M-EVENT-02.cancel-dialog'), findsOneWidget);
      expect(
        find.text('This text contains a word that is not allowed.'),
        findsOneWidget,
      );
    });

    testWidgets('a cancelled night names the canceller and quotes the note '
        '(M-NIGHT-08.cancelled)', (tester) async {
      final cancelled = {
        ...night(state: 'cancelled', cancelled: 'room_moderator'),
        'cancelled_by': selin,
        'cancelled_by_name': 'selin',
        'cancel_note': note,
      };
      await openAt(tester, Paths.night(nightId), {'GET $nightPath': cancelled});
      expect(find.text('Cancelled by selin'), findsOneWidget);
      expect(find.text('"$note" · selin'), findsOneWidget);

      await pumpWithRouter(
        tester,
        MovieNightCard(night: api.MovieNight.fromJson(cancelled)),
      );
      expect(byId('M-NIGHT-08.$nightId.cancel-note'), findsOneWidget);
      expect(find.text('Cancelled by selin'), findsOneWidget);
    });

    testWidgets('a cancelled event names the canceller and quotes the note '
        '(M-EVENT-03.event-cancelled)', (tester) async {
      final cancelled = {
        ...event(cancelled: 'room_moderator'),
        'cancelled_by': selin,
        'cancelled_by_name': 'selin',
        'cancel_note': 'The screening was moved to January.',
      };
      await openAt(tester, Paths.event(eventId), {'GET $eventPath': cancelled});
      expect(find.textContaining('selin cancelled it.'), findsOneWidget);
      expect(byId('M-EVENT-02.cancel-note'), findsOneWidget);

      await pumpWithRouter(
        tester,
        FilmEventCard(event: api.FilmEvent.fromJson(cancelled)),
      );
      expect(find.text('Cancelled by selin'), findsOneWidget);
      expect(
        find.text('"The screening was moved to January." · selin'),
        findsOneWidget,
      );
    });

    testWidgets('a deleted canceller keeps their name', (tester) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': {
          ...night(state: 'cancelled', cancelled: 'room_moderator'),
          'cancelled_by': null,
          'cancelled_by_name': 'mert',
        },
      });
      expect(find.text('Cancelled by mert'), findsOneWidget);
    });
  });

  group('BG-SCR-05 the previous start of a changed night or event', () {
    const eventPath = '/api/film-events/$eventId';

    testWidgets('a moved night says when it was (M-NIGHT-08.time-changed, '
        'UI-082)', (tester) async {
      final was = DateTime.now().add(const Duration(days: 2)).toUtc();
      final moved = {
        ...night(timeChanged: true),
        'previous_starts_at': was.toIso8601String(),
      };
      await openAt(tester, Paths.night(nightId), {'GET $nightPath': moved});
      expect(byId('M-NIGHT-03.time-changed'), findsOneWidget);
      expect(find.textContaining('was ${dayTime(was)}'), findsOneWidget);

      await pumpWithRouter(
        tester,
        MovieNightCard(night: api.MovieNight.fromJson(moved)),
      );
      expect(find.textContaining('(was ${dayTime(was)})'), findsOneWidget);
    });

    testWidgets('a moved event says when it was (M-EVENT-02)', (tester) async {
      final was = DateTime.now().add(const Duration(days: 4)).toUtc();
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': {
          ...event(changed: true),
          'previous_starts_at': was.toIso8601String(),
        },
      });
      expect(byId('M-EVENT-02.changed'), findsOneWidget);
      expect(find.textContaining('Was ${dayTime(was)}.'), findsOneWidget);
    });
  });
}
