import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/users/models/privacy_level.dart';
import 'package:solaris/api/generated/users/models/privacy_settings.dart';
import 'package:solaris/features/identity/privacy_rules.dart';

const _public = PrivacyLevel.public;
const _matches = PrivacyLevel.matchesOnly;
const _private = PrivacyLevel.private;

PrivacySettings _settings({
  PrivacyLevel profile = _public,
  PrivacyLevel diary = _public,
  PrivacyLevel reviews = _public,
  PrivacyLevel lists = _public,
  PrivacyLevel watchlist = _public,
  PrivacyLevel stats = _public,
  bool twins = true,
}) => PrivacySettings(
  profile: profile,
  diary: diary,
  reviews: reviews,
  lists: lists,
  watchlist: watchlist,
  stats: stats,
  useRatingsForTwins: twins,
);

void main() {
  group('effectiveLevel (spec §11.2 rule 5: the stricter wins)', () {
    const levels = PrivacyLevel.values;
    for (final profile in levels) {
      for (final section in levels) {
        test('profile ${profile.value} × section ${section.value}', () {
          final expected = profile.index > section.index ? profile : section;
          expect(effectiveLevel(profile, section), expected);
        });
      }
    }
  });

  group('canSee', () {
    test('visitors and logged-in users see public only', () {
      for (final viewer in [Viewer.visitor, Viewer.loggedIn]) {
        expect(canSee(viewer, _public), isTrue);
        expect(canSee(viewer, _matches), isFalse);
        expect(canSee(viewer, _private), isFalse);
      }
    });

    test('a match sees public and matches only, never private', () {
      expect(canSee(Viewer.match, _public), isTrue);
      expect(canSee(Viewer.match, _matches), isTrue);
      expect(canSee(Viewer.match, _private), isFalse);
    });
  });

  group('Section', () {
    test('five sections in the design order with their labels', () {
      expect(Section.values.map((s) => s.label), [
        'Diary',
        'Reviews',
        'Lists',
        'Watchlist',
        'Statistics',
      ]);
    });

    test('levelOf reads the matching field', () {
      final settings = _settings(
        diary: _matches,
        reviews: _private,
        lists: _public,
        watchlist: _private,
        stats: _matches,
      );
      expect(Section.values.map((s) => s.levelOf(settings)), [
        _matches,
        _private,
        _public,
        _private,
        _matches,
      ]);
    });

    test('change sets only its own field', () {
      expect(Section.stats.change(_private).toJson(), {'stats': 'private'});
      expect(Section.diary.change(_matches).toJson(), {
        'diary': 'matches_only',
      });
    });
  });

  group('visibleSections (what a viewer of my cinema gets)', () {
    final mixed = _settings(
      diary: _matches,
      watchlist: _private,
      stats: _matches,
    );

    test('visitor: only the public sections', () {
      expect(visibleSections(mixed, Viewer.visitor), [
        Section.reviews,
        Section.lists,
      ]);
    });

    test('match: everything but the private sections', () {
      expect(visibleSections(mixed, Viewer.match), [
        Section.diary,
        Section.reviews,
        Section.lists,
        Section.stats,
      ]);
    });

    test('a hidden profile shows nothing at all', () {
      final private = _settings(profile: _private);
      for (final viewer in Viewer.values) {
        expect(visibleSections(private, viewer), isEmpty);
      }
      expect(
        visibleSections(_settings(profile: _matches), Viewer.loggedIn),
        isEmpty,
      );
      expect(
        visibleSections(_settings(profile: _matches), Viewer.match),
        hasLength(5),
      );
    });
  });

  group('previewSentence (M-PRIVACY-02 banner)', () {
    test('the design example for a visitor', () {
      final settings = _settings(
        diary: _matches,
        watchlist: _private,
        stats: _matches,
      );
      expect(
        previewSentence(settings, Viewer.visitor),
        "Diary and Statistics are for matches and Watchlist is private, so visitors don't see them.",
      );
    });

    test('the design example for a match', () {
      final settings = _settings(
        diary: _matches,
        watchlist: _private,
        stats: _matches,
      );
      expect(
        previewSentence(settings, Viewer.match),
        'Film twins see everything except your private Watchlist.',
      );
    });

    test('one hidden section reads in the singular', () {
      expect(
        previewSentence(_settings(stats: _matches), Viewer.loggedIn),
        "Statistics is for matches, so logged-in users don't see it.",
      );
    });

    test('nothing hidden', () {
      expect(
        previewSentence(_settings(), Viewer.visitor),
        'Visitors see everything.',
      );
    });

    test('a hidden profile gets the not-found screen', () {
      expect(
        previewSentence(_settings(profile: _private), Viewer.visitor),
        'Your profile is Private, so visitors get this screen.',
      );
      expect(
        previewSentence(_settings(profile: _matches), Viewer.loggedIn),
        'Your profile is Matches only, so logged-in users get this screen.',
      );
    });

    test('three hidden sections are listed with commas', () {
      final settings = _settings(
        diary: _private,
        lists: _private,
        stats: _private,
      );
      expect(
        previewSentence(settings, Viewer.match),
        'Film twins see everything except your private Diary, Lists and Statistics.',
      );
    });
  });

  group('texts', () {
    test('level labels from the design', () {
      expect(PrivacyLevel.values.map(levelLabel), [
        'Public',
        'Matches only',
        'Private',
      ]);
    });

    test('profile explanation (copy.md, Help)', () {
      expect(
        profileExplain(_public),
        'Everyone can see your cinema, even without logging in.',
      );
      expect(
        profileExplain(_matches),
        'Only your film twins can see your cinema. Everyone else gets "not found".',
      );
      expect(
        profileExplain(_private),
        'Only you can see your cinema. Everyone else gets "not found".',
      );
    });

    test('section explanation, limited by the profile or not', () {
      expect(
        sectionExplain(_public, _matches),
        'Only your film twins (mutual matches) can see it.',
      );
      expect(
        sectionExplain(_private, _public),
        'Limited by profile: Private. Only you can see it.',
      );
      expect(
        sectionExplain(_matches, _public),
        'Limited by profile: Matches only. Only your film twins (mutual matches) can see it.',
      );
    });

    test('who can see my ratings follows the Diary (UI-187)', () {
      expect(
        ratingsExplain(_public, _public),
        'Your ratings follow your Diary: everyone can see them, even without '
        'logging in.',
      );
      expect(
        ratingsExplain(_public, _matches),
        'Your ratings follow your Diary: only your film twins can see them.',
      );
      expect(
        ratingsExplain(_private, _public),
        'Your ratings follow your Diary: only you can see them.',
      );
    });

    test('isLimited: the profile is stricter than the section', () {
      expect(isLimited(_private, _public), isTrue);
      expect(isLimited(_matches, _private), isFalse);
      expect(isLimited(_public, _public), isFalse);
    });
  });
}
