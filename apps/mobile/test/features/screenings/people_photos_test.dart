import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/screenings/parts.dart' show AvatarRow;

import '../../support/app.dart';
import '../../support/photo.dart';
import 'fixtures.dart';

/// #483: the people of a night or event show the profile photo the API gives me a version of,
/// and their initials without one.
void main() {
  final withPhoto = {...deniz, 'photo_version': 'v1'};

  Finder imagesIn(Finder of) =>
      find.descendant(of: of, matching: find.byType(Image));

  /// Opens the people sheet from the row next to the avatars.
  Future<void> openPeople(WidgetTester tester) async {
    final row = find
        .ancestor(of: find.byType(AvatarRow), matching: find.byType(Row))
        .first;
    await tester.tap(
      find.descendant(of: row, matching: find.byType(InkWell)).first,
    );
    await tester.pumpAndSettle();
  }

  testWidgets('a Movie Night: the avatar row and the people sheet', (
    tester,
  ) async {
    final app = await openAt(tester, Paths.night(nightId), {
      'GET /api/movie-nights/$nightId': night(
        participants: [withPhoto, ece, selin],
      ),
      'GET /api/profiles/deniz/photo': photoAnswer(),
    });
    await tester.pumpAndSettle();

    expect(imagesIn(find.byType(AvatarRow)), findsOneWidget);
    expect(
      app.to('/api/profiles/deniz/photo').first.queryParameters['v'],
      'v1',
    );

    await openPeople(tester);
    final list = '${ScreenIds.movieNight}.people-sheet.list';
    expect(imagesIn(byId('$list.deniz')), findsOneWidget);
    expect(imagesIn(byId('$list.selin')), findsNothing);
    expect(
      find.descendant(of: byId('$list.selin'), matching: find.text('SE')),
      findsOneWidget,
    );
  });

  testWidgets('a Film Event: the avatar row and the people sheet', (
    tester,
  ) async {
    await openAt(tester, Paths.event(eventId), {
      'GET /api/film-events/$eventId': event(going: [withPhoto, selin]),
      'GET /api/profiles/deniz/photo': photoAnswer(),
    });
    await tester.pumpAndSettle();

    expect(imagesIn(find.byType(AvatarRow)), findsOneWidget);

    await openPeople(tester);
    final list = '${ScreenIds.filmEvent}.people-sheet.list';
    expect(imagesIn(byId('$list.deniz')), findsOneWidget);
    expect(imagesIn(byId('$list.selin')), findsNothing);
  });
}
