import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/design.dart';

import '../support/design.dart';

void main() {
  test(
    'tmdbImage builds the TMDB address at a size, or null without a path',
    () {
      expect(tmdbImage('/abc.jpg'), 'https://image.tmdb.org/t/p/w342/abc.jpg');
      expect(
        tmdbImage('/abc.jpg', size: TmdbSize.w780),
        'https://image.tmdb.org/t/p/w780/abc.jpg',
      );
      expect(tmdbImage(null), isNull);
      expect(tmdbImage(''), isNull);
    },
  );

  testWidgets(
    'PosterImage: a 2:3 poster that is no link and is silent for screen readers',
    (tester) async {
      final handle = tester.ensureSemantics();
      await pumpDesign(
        tester,
        const Center(child: PosterImage(posterUrl: null, width: 36)),
      );
      final size = tester.getSize(find.byType(PosterImage));
      expect(size.width, 36);
      expect(size.height, closeTo(54, 0.01));
      expect(find.byType(FilmLink), findsNothing);
      expect(find.byType(InkWell), findsNothing);
      expect(
        find.semantics.byPredicate((node) => node.flagsCollection.isImage),
        findsNothing,
      );
      handle.dispose();
    },
  );
}
