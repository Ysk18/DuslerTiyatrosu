/// The privacy rules as the app shows them (identity spec §11.2, rule 5): pure functions, no IO.
/// The API decides who sees what; these only explain it and drive the preview (M-PRIVACY-02).
library;

import '../../api/generated/users/models/privacy_change.dart';
import '../../api/generated/users/models/privacy_level.dart';
import '../../api/generated/users/models/privacy_settings.dart';

/// The sections of a cinema with their own level, in the design's order.
enum Section {
  diary('Diary', 'diary'),
  reviews('Reviews', 'reviews'),
  lists('Lists', 'lists'),
  watchlist('Watchlist', 'watchlist'),
  stats('Statistics', 'statistics');

  const Section(this.label, this.key);

  final String label;

  /// The test id element (`M-PRIVACY-01.statistics`).
  final String key;

  PrivacyLevel levelOf(PrivacySettings settings) => switch (this) {
    diary => settings.diary,
    reviews => settings.reviews,
    lists => settings.lists,
    watchlist => settings.watchlist,
    stats => settings.stats,
  };

  /// A change of this section only.
  PrivacyChange change(PrivacyLevel level) => switch (this) {
    diary => PrivacyChange(diary: level),
    reviews => PrivacyChange(reviews: level),
    lists => PrivacyChange(lists: level),
    watchlist => PrivacyChange(watchlist: level),
    stats => PrivacyChange(stats: level),
  };
}

/// Who looks at the cinema in the preview.
enum Viewer {
  visitor('Visitor', 'VISITOR', 'visitors', 'visitor'),
  loggedIn('Logged in', 'LOGGED-IN USER', 'logged-in users', 'logged-in'),
  match('Match', 'MATCH', 'film twins', 'match');

  const Viewer(this.label, this.banner, this.plural, this.key);

  /// The segment in the preview banner.
  final String label;

  /// "PREVIEW AS: {banner}".
  final String banner;
  final String plural;

  /// The test id element (`M-PRIVACY-02.viewer.logged-in`).
  final String key;
}

/// [settings] with [change] applied.
PrivacySettings applyChange(PrivacySettings settings, PrivacyChange change) =>
    PrivacySettings(
      profile: change.profile ?? settings.profile,
      diary: change.diary ?? settings.diary,
      reviews: change.reviews ?? settings.reviews,
      lists: change.lists ?? settings.lists,
      watchlist: change.watchlist ?? settings.watchlist,
      stats: change.stats ?? settings.stats,
      useRatingsForTwins:
          change.useRatingsForTwins ?? settings.useRatingsForTwins,
    );

/// One change with the fields of both; [later] wins where both set a field.
PrivacyChange mergeChanges(PrivacyChange earlier, PrivacyChange later) =>
    PrivacyChange(
      profile: later.profile ?? earlier.profile,
      diary: later.diary ?? earlier.diary,
      reviews: later.reviews ?? earlier.reviews,
      lists: later.lists ?? earlier.lists,
      watchlist: later.watchlist ?? earlier.watchlist,
      stats: later.stats ?? earlier.stats,
      useRatingsForTwins:
          later.useRatingsForTwins ?? earlier.useRatingsForTwins,
    );

/// The level that applies to a section: the stricter of the section's and the profile's.
PrivacyLevel effectiveLevel(PrivacyLevel profile, PrivacyLevel section) =>
    profile.index > section.index ? profile : section;

/// Whether the profile is stricter than the section, so the section's own level does not apply.
bool isLimited(PrivacyLevel profile, PrivacyLevel section) =>
    profile.index > section.index;

/// Whether [viewer] sees something whose effective level is [level]. A logged-in user who is not
/// a match sees what a visitor sees.
bool canSee(Viewer viewer, PrivacyLevel level) => switch (level) {
  PrivacyLevel.public => true,
  PrivacyLevel.matchesOnly => viewer == Viewer.match,
  PrivacyLevel.private => false,
};

/// The sections [viewer] sees on my cinema; none when the whole profile is hidden from them.
List<Section> visibleSections(PrivacySettings settings, Viewer viewer) {
  if (!canSee(viewer, settings.profile)) return const [];
  return [
    for (final section in Section.values)
      if (canSee(
        viewer,
        effectiveLevel(settings.profile, section.levelOf(settings)),
      ))
        section,
  ];
}

/// The sentence in the preview banner: why [viewer] does not see some sections.
String previewSentence(PrivacySettings settings, Viewer viewer) {
  if (!canSee(viewer, settings.profile)) {
    return 'Your profile is ${levelLabel(settings.profile)}, so ${viewer.plural} get this '
        'screen.';
  }
  final hidden = [
    for (final section in Section.values)
      if (!canSee(
        viewer,
        effectiveLevel(settings.profile, section.levelOf(settings)),
      ))
        section,
  ];
  final who = _capitalized(viewer.plural);
  if (hidden.isEmpty) return '$who see everything.';
  if (viewer == Viewer.match) {
    return '$who see everything except your private ${_join(hidden)}.';
  }
  final forMatches = [
    for (final section in hidden)
      if (section.levelOf(settings) == PrivacyLevel.matchesOnly) section,
  ];
  final private = [
    for (final section in hidden)
      if (section.levelOf(settings) == PrivacyLevel.private) section,
  ];
  final reasons = [
    if (forMatches.isNotEmpty)
      '${_join(forMatches)} ${_is(forMatches)} for matches',
    if (private.isNotEmpty) '${_join(private)} ${_is(private)} private',
  ];
  final them = hidden.length == 1 ? 'it' : 'them';
  return "${reasons.join(' and ')}, so ${viewer.plural} don't see $them.";
}

/// "Public", "Matches only", "Private".
String levelLabel(PrivacyLevel level) => switch (level) {
  PrivacyLevel.public => 'Public',
  PrivacyLevel.matchesOnly => 'Matches only',
  PrivacyLevel.private => 'Private',
};

/// What the profile level means (copy.md, PRIVACY / SAFETY, Help).
String profileExplain(PrivacyLevel level) => switch (level) {
  PrivacyLevel.public =>
    'Everyone can see your cinema, even without logging in.',
  PrivacyLevel.matchesOnly =>
    'Only your film twins can see your cinema. Everyone else gets "not found".',
  PrivacyLevel.private =>
    'Only you can see your cinema. Everyone else gets "not found".',
};

/// What a section's level means, with "Limited by profile: {level}." when the profile applies.
String sectionExplain(PrivacyLevel profile, PrivacyLevel section) {
  final sentence = switch (effectiveLevel(profile, section)) {
    PrivacyLevel.public => 'Everyone can see it, even without logging in.',
    PrivacyLevel.matchesOnly =>
      'Only your film twins (mutual matches) can see it.',
    PrivacyLevel.private => 'Only you can see it.',
  };
  return isLimited(profile, section)
      ? 'Limited by profile: ${levelLabel(profile)}. $sentence'
      : sentence;
}

/// Who can see my individual ratings (UI-187): they are Diary data (diary entries, watched
/// shelves, the rating on a review, shared favorites of twins), so they follow the Diary's
/// level after the profile's limit. Film twins and the film's average use them without names.
String ratingsExplain(PrivacyLevel profile, PrivacyLevel diary) {
  final who = switch (effectiveLevel(profile, diary)) {
    PrivacyLevel.public => 'everyone can see them, even without logging in',
    PrivacyLevel.matchesOnly => 'only your film twins can see them',
    PrivacyLevel.private => 'only you can see them',
  };
  return 'Your ratings follow your Diary: $who.';
}

String _join(List<Section> sections) {
  final labels = sections.map((section) => section.label).toList();
  if (labels.length == 1) return labels.single;
  return '${labels.sublist(0, labels.length - 1).join(', ')} and ${labels.last}';
}

String _is(List<Section> sections) => sections.length == 1 ? 'is' : 'are';

String _capitalized(String text) => text[0].toUpperCase() + text.substring(1);
