/// The checks the create and change forms make before sending (the server checks again).
library;

/// FR-13.1: both times in the future, voting closing before the start; `null` when fine.
String? nightTimesProblem({
  required DateTime start,
  required DateTime? deadline,
  required DateTime now,
}) {
  if (!start.isAfter(now) || (deadline != null && !deadline.isAfter(now))) {
    return 'Pick a time in the future.';
  }
  if (deadline != null && !deadline.isBefore(start)) {
    return 'Voting has to close before the night starts.';
  }
  return null;
}

/// The times a new night starts with (M-NIGHT-02): two days ahead at 21:00, voting closing
/// 22 hours before the start ("Set to 22 hours before the start").
(DateTime, DateTime) defaultNightTimes(DateTime now) {
  final local = now.toLocal();
  final start = DateTime(local.year, local.month, local.day + 2, 21);
  return (start, start.subtract(const Duration(hours: 22)));
}

/// The time a new event starts with (M-EVENT-01): a week ahead at 20:00.
DateTime defaultEventTime(DateTime now) {
  final local = now.toLocal();
  return DateTime(local.year, local.month, local.day + 7, 20);
}

/// A secure link (FR-15.3): empty is fine, anything else must be `https://`.
bool isSecureLink(String value) {
  final text = value.trim();
  return text.isEmpty ||
      RegExp(r'^https://\S+$', caseSensitive: false).hasMatch(text);
}

/// FR-14.1: what an event needs before it is sent; `null` when fine.
String? eventProblem({
  required bool hasFilm,
  required DateTime start,
  required DateTime now,
  required String venueName,
  required String venueAddress,
  required List<String> links,
}) {
  if (!hasFilm) return 'Choose a film.';
  if (!start.isAfter(now)) return 'Pick a time in the future.';
  if (venueName.trim().isEmpty) return 'Enter the venue name.';
  if (venueAddress.trim().isEmpty) return 'Enter the venue address.';
  if (!links.every(isSecureLink)) return 'Use a secure https:// link';
  return null;
}

/// An optional text as the API takes it: trimmed, `null` when empty.
String? optionalText(String value) {
  final text = value.trim();
  return text.isEmpty ? null : text;
}
