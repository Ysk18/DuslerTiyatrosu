/// The screenings screens' rules and words without widgets: dates in the phone's time zone, the
/// form checks (the server checks again), who cancelled, and the API's refusals in the design's
/// words (`design/copy.md`, NIGHT and EVENT).
library;

import 'package:dio/dio.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../core/api/api_error.dart';

/// The most candidates a night holds (C2, FR-13.4).
const maxCandidates = 10;

/// How far ahead a Movie Night and a Film Event may start (decision 37).
const nightDays = 180;
const eventDays = 365;

/// The server's text limits (`crates/screenings/src/domain.rs`).
const titleMax = 80;
const venueNameMax = 100;
const venueAddressMax = 200;
const noteMax = 500;

const _months = [
  'Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', //
  'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec',
];
const _weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

String _two(int n) => n.toString().padLeft(2, '0');

/// `21:00` in the phone's time zone.
String clock(DateTime date) {
  final local = date.toLocal();
  return '${_two(local.hour)}:${_two(local.minute)}';
}

/// `Fri 20 Nov`.
String dayLabel(DateTime date) {
  final local = date.toLocal();
  return '${_weekdays[local.weekday - 1]} ${local.day} ${_months[local.month - 1]}';
}

/// `Fri`.
String weekday(DateTime date) => _weekdays[date.toLocal().weekday - 1];

/// `Nov`.
String month(DateTime date) => _months[date.toLocal().month - 1];

/// `Fri 20 Nov, 21:00`.
String dayTime(DateTime date) => '${dayLabel(date)}, ${clock(date)}';

/// `Thu 23:00` for a time within a week from now; further away the weekday alone would name the
/// wrong day, so it is `Thu 19 Nov, 23:00`.
String weekdayTime(DateTime date) =>
    _withinAWeek(date) ? '${weekday(date)} ${clock(date)}' : dayTime(date);

/// Under a ticket's day: `19:30`, or `Nov 19:30` when the day is further away than a week.
String stubTime(DateTime date) =>
    _withinAWeek(date) ? clock(date) : '${month(date)} ${clock(date)}';

bool _withinAWeek(DateTime date) =>
    date.difference(DateTime.now()).abs() < const Duration(days: 6);

/// `2 h 4 min` for a runtime, null when unknown.
String? runtime(int? minutes) {
  if (minutes == null || minutes <= 0) return null;
  final h = minutes ~/ 60;
  final m = minutes % 60;
  if (h == 0) return '$m min';
  return m == 0 ? '$h h' : '$h h $m min';
}

/// "1 film", "8 films".
String count(int n, String one, [String? many]) =>
    '$n ${n == 1 ? one : (many ?? '${one}s')}';

/// The phone's time zone for "Your time zone: …".
String timeZoneName() {
  final now = DateTime.now();
  return timeZoneText(now.timeZoneName, now.timeZoneOffset);
}

/// [name], or `UTC+3`, `UTC-3:30` when the phone only knows a number for it: Android calls
/// Istanbul "+03" (MOB-045).
String timeZoneText(String name, Duration offset) {
  if (RegExp('[A-Za-z]').hasMatch(name)) return name;
  final minutes = offset.inMinutes.abs();
  final rest = minutes % 60;
  return 'UTC${offset.isNegative ? '-' : '+'}${minutes ~/ 60}'
      '${rest == 0 ? '' : ':${_two(rest)}'}';
}

/// A new night's start: two days ahead at 21:00.
DateTime defaultStart(DateTime now) =>
    DateTime(now.year, now.month, now.day + 2, 21);

/// The default deadline: the evening before the start, 23:00 (M-NIGHT-02, W-NIGHT-03).
DateTime defaultDeadline(DateTime start) =>
    DateTime(start.year, start.month, start.day - 1, 23);

/// A new event's start: a week ahead at 20:00.
DateTime defaultEventStart(DateTime now) =>
    DateTime(now.year, now.month, now.day + 7, 20);

/// The last day a date field offers.
DateTime horizon(DateTime now, int days) =>
    DateTime(now.year, now.month, now.day + days, 23, 59);

/// The problems of a night's two times: `start` and `deadline`, null when fine.
({String? start, String? deadline}) nightTimeProblems({
  required DateTime start,
  required DateTime? deadline,
  required DateTime now,
}) {
  String? startProblem;
  String? deadlineProblem;
  if (!start.isAfter(now)) {
    startProblem = 'Pick a time in the future.';
  } else if (start.isAfter(horizon(now, nightDays))) {
    startProblem = 'Pick a start within the next 180 days.';
  }
  if (deadline != null) {
    if (!deadline.isAfter(now)) {
      deadlineProblem = 'Pick a time in the future.';
    } else if (!deadline.isBefore(start)) {
      deadlineProblem = 'Voting has to close before the night starts.';
    }
  }
  return (start: startProblem, deadline: deadlineProblem);
}

/// A secure link (FR-15.3): empty is fine, anything else must be `https://`.
bool isSecureLink(String value) {
  final text = value.trim();
  return text.isEmpty ||
      RegExp(r'^https://\S+$', caseSensitive: false).hasMatch(text);
}

/// An optional text as the API takes it: trimmed, null when empty.
String? optionalText(String value) {
  final text = value.trim();
  return text.isEmpty ? null : text;
}

/// The fields of the event forms a problem belongs to.
enum EventField {
  film,
  start,
  venueName,
  venueAddress,
  ticket,
  festival,
  note,
  form,
}

/// The problems of a Film Event before it is sent (FR-14.1, FR-15.3).
Map<EventField, String> eventProblems({
  required bool hasFilm,
  required DateTime start,
  required DateTime now,
  required String venueName,
  required String venueAddress,
  required String ticket,
  required String festival,
}) => {
  if (!hasFilm) EventField.film: 'Choose a film.',
  if (!start.isAfter(now))
    EventField.start: 'Pick a time in the future.'
  else if (start.isAfter(horizon(now, eventDays)))
    EventField.start: 'Pick a date within the next year.',
  if (venueName.trim().isEmpty) EventField.venueName: 'Enter the venue name.',
  if (venueAddress.trim().isEmpty)
    EventField.venueAddress: 'Enter the venue address.',
  if (!isSecureLink(ticket)) EventField.ticket: 'Use a secure https:// link.',
  if (!isSecureLink(festival))
    EventField.festival: 'Use a secure https:// link.',
};

/// Where a server refusal of a night or event form belongs, in the design's words.
({String field, String text}) formProblem(String message) {
  if (message.contains('at most 180 days')) {
    return (field: 'start', text: 'Pick a start within the next 180 days.');
  }
  if (message.contains('at most 365 days')) {
    return (field: 'start', text: 'Pick a date within the next year.');
  }
  if (message.contains('deadline must be before')) {
    return (
      field: 'deadline',
      text: 'Voting has to close before the night starts.',
    );
  }
  if (message.contains('deadline must be in the future')) {
    return (field: 'deadline', text: 'Pick a time in the future.');
  }
  if (message.contains('must be in the future')) {
    return (field: 'start', text: 'Pick a time in the future.');
  }
  if (message.contains('blocked site')) {
    return (field: 'link', text: 'This site is blocked');
  }
  if (message.contains('https')) {
    return (field: 'link', text: 'Use a secure https:// link.');
  }
  return (field: 'form', text: message);
}

/// The event field a refused link ([message], a `422`) stands in. The server does not name it, so
/// it is the only field the refusal can be about, or the form when there are several.
EventField linkField(
  String message, {
  required String ticket,
  required String festival,
  required String venueName,
  required String venueAddress,
  required String note,
}) {
  final link = RegExp(
    r'https?://|www\.|\.[a-z]{2,}(/|\b)',
    caseSensitive: false,
  );
  // As the server reads one URL: `https://`, without a user part.
  final secure = RegExp(
    r'^https://[^@/?#\\\s]+([/?#]\S*)?$',
    caseSensitive: false,
  );
  final insecure = message.contains('https');
  bool alone(String text) =>
      text.trim().isNotEmpty && (!insecure || !secure.hasMatch(text.trim()));
  bool within(String text) => link.hasMatch(text);
  final fields = [
    if (alone(ticket)) EventField.ticket,
    if (alone(festival)) EventField.festival,
    if (within(venueName)) EventField.venueName,
    if (within(venueAddress)) EventField.venueAddress,
    if (within(note)) EventField.note,
  ];
  return fields.length == 1 ? fields.single : EventField.form;
}

/// Whether [error] is the API's `404`: the thing is missing or hidden from me.
bool isNotFound(Object error) =>
    error is DioException && ApiError.from(error).status == 404;

/// When a `429` lets the user try again, for a rate-limited button.
DateTime? retryAt(Object error) {
  if (error is! DioException) return null;
  final failure = ApiError.from(error);
  if (failure.status != 429) return null;
  return DateTime.now().add(failure.retryAfter ?? const Duration(minutes: 1));
}

/// The message of a failed call: the server's own sentence for a refusal, else a general one.
String failureText(Object error) {
  if (error is! DioException) return 'Something went wrong. Try again.';
  final failure = ApiError.from(error);
  if (failure.isNetwork) {
    return "Couldn't reach Solaris. Check your connection.";
  }
  if (failure.status == 429) return 'Too many changes. Try again in a minute.';
  if ((failure.status ?? 0) >= 500) return 'Something went wrong. Try again.';
  return failure.message;
}

/// A night's name: its title, or "Movie Night".
String nightName(api.MovieNight night) {
  final title = night.title?.trim();
  return title == null || title.isEmpty ? 'Movie Night' : title;
}

String creatorName(api.MovieNight night) =>
    night.createdBy?.username ?? night.createdByName;

/// Whether the vote is still open for votes, joins and new candidates.
bool votingOpen(api.MovieNight night, DateTime now) =>
    night.state == api.NightState.voting && night.votingDeadline.isAfter(now);

/// The optional note of a cancel (BG-SCR-06): at most this many characters.
const cancelNoteMax = 200;

/// The cancel body: `{}` without a note, `{note}` trimmed otherwise (decision 10).
api.CancelInput cancelBody(String note) {
  final text = note.trim();
  return text.isEmpty ? const api.CancelInput() : api.CancelInput(note: text);
}

/// Who cancelled, as the server names them (BG-SCR-06): the canceller, their stored name after
/// they deleted their account, or for `creator` the creator; null for a room moderator the
/// server hides from me (blocked, suspended) or one who cancelled before names were kept.
String? _canceller({
  required api.ScreeningUser? by,
  required String? byName,
  required bool creator,
  required String creatorName,
}) => by?.username ?? byName ?? (creator ? creatorName : null);

String? nightCanceller(api.MovieNight night) => _canceller(
  by: night.cancelledBy,
  byName: night.cancelledByName,
  creator: night.cancelled == api.NightCancelReason.creator,
  creatorName: creatorName(night),
);

String? eventCancellerName(api.FilmEvent event) => _canceller(
  by: event.cancelledBy,
  byName: event.cancelledByName,
  creator: event.cancelled == api.EventCancelReason.creator,
  creatorName: eventCreator(event),
);

/// The canceller's note, quoted with their name: `"Half of us are sick, next week!" · deniz`
/// (M-NIGHT-08.cancelled, M-EVENT-03.event-cancelled); null without a note (the server leaves
/// it out when the canceller is hidden from me).
String? _quoted(String? note, String? name) {
  if (note == null || note.trim().isEmpty) return null;
  return name == null ? '"$note"' : '"$note" · $name';
}

String? nightCancelNote(api.MovieNight night) =>
    _quoted(night.cancelNote, nightCanceller(night));

String? eventCancelNote(api.FilmEvent event) =>
    _quoted(event.cancelNote, eventCancellerName(event));

/// Who cancelled a night ("Cancelled by deniz", FR-13.10, BG-SCR-06).
String nightCancelText(api.MovieNight night) => switch (night.cancelled) {
  api.NightCancelReason.creator || api.NightCancelReason.roomModerator
      when nightCanceller(night) != null =>
    'Cancelled by ${nightCanceller(night)}',
  api.NightCancelReason.creator => 'Cancelled by ${creatorName(night)}',
  api.NightCancelReason.roomModerator => 'Cancelled by a room moderator',
  api.NightCancelReason.noParticipants => 'Cancelled: everyone left',
  api.NightCancelReason.noFilm => 'Cancelled: no film was picked in time',
  api.NightCancelReason.roomClosed => 'Cancelled: the room was closed',
  api.NightCancelReason.moderation => 'Removed by a moderator',
  null => 'Cancelled',
};

String eventCreator(api.FilmEvent event) =>
    event.createdBy?.username ?? event.createdByName;

/// Who cancelled an event, as "{name} cancelled it." names them.
String eventCanceller(api.FilmEvent event) => switch (event.cancelled) {
  api.EventCancelReason.creator =>
    eventCancellerName(event) ?? eventCreator(event),
  api.EventCancelReason.roomModerator =>
    eventCancellerName(event) ?? 'A room moderator',
  api.EventCancelReason.moderation => 'A moderator',
  _ => 'The room',
};

/// "Cancelled by deniz" on the event card.
String eventCancelText(api.FilmEvent event) => switch (event.cancelled) {
  api.EventCancelReason.creator || api.EventCancelReason.roomModerator
      when eventCancellerName(event) != null =>
    'Cancelled by ${eventCancellerName(event)}',
  api.EventCancelReason.creator => 'Cancelled by ${eventCreator(event)}',
  api.EventCancelReason.roomModerator => 'Cancelled by a room moderator',
  api.EventCancelReason.roomClosed => 'Cancelled: the room was closed',
  api.EventCancelReason.moderation => 'Removed by a moderator',
  null => 'Cancelled',
};

/// Whether a Film Event has started.
bool hasStarted(api.FilmEvent event, DateTime now) =>
    !event.startsAt.isAfter(now);

/// A Film Event is past once its day has ended in the phone's time zone.
bool isPast(api.FilmEvent event, DateTime now) {
  final start = event.startsAt.toLocal();
  return !now.isBefore(DateTime(start.year, start.month, start.day + 1));
}

/// "You, Deniz and 11 more are going" for who is going.
String goingText(api.FilmEvent event, String? me) {
  final others = event.going
      .where((user) => user.username != me)
      .map((user) => user.username)
      .toList();
  final named = [if (event.me.going) 'You', ...others].take(3).toList();
  final rest = event.goingCount - named.length;
  if (named.isEmpty) return '${event.goingCount} going';
  final names = rest > 0
      ? '${named.join(', ')} and $rest more'
      : named.length == 1
      ? named.first
      : '${named.sublist(0, named.length - 1).join(', ')} and ${named.last}';
  return '$names ${named.length == 1 && rest <= 0 && !event.me.going ? 'is' : 'are'} going';
}

/// The candidate's source line: "Picked for this group" / "Added by @deniz".
({String text, String? username}) sourceOf(api.Candidate candidate) {
  if (candidate.source == api.CandidateSource.suggested) {
    return (text: 'Picked for this group', username: null);
  }
  final by = candidate.addedBy?.username;
  if (by != null) return (text: 'Added by', username: by);
  final name = candidate.addedByName;
  if (name != null) return (text: 'Added by $name', username: null);
  return (text: 'Added by a participant', username: null);
}

/// "Wim Wenders", "Joel Coen, Ethan Coen"; null until catalog stored the film's details
/// (BG-SCR-07).
String? directorNames(api.ScreeningFilm film) {
  final names = film.directors.map((director) => director.name).join(', ');
  return names.isEmpty ? null : names;
}

/// How the winner won, as M-NIGHT-05's eyebrow says it (BG-SCR-04): "The votes are in · 6 yes"
/// for `votes` and `tie_break`, "Picked after nobody said yes" for a pick (never "the votes are
/// in", UI-145); "The votes are in" while the server does not say (the contract placeholder).
String winnerEyebrow(api.MovieNight night) {
  final yes = night.winnerYes;
  return switch (night.decision) {
    api.NightDecision.pick => 'Picked after nobody said yes',
    api.NightDecision.votes || api.NightDecision.tieBreak when yes != null =>
      'The votes are in · $yes yes',
    _ => 'The votes are in',
  };
}

/// [platform] as catalog's [api.PlatformDto]: the same fields (BG-SCR-07), so the platform
/// chips take both.
api.PlatformDto platformOf(api.ScreeningPlatform platform) => api.PlatformDto(
  key: platform.key,
  kinds: platform.kinds,
  logoPath: platform.logoPath,
  name: platform.name,
  searchUrl: platform.searchUrl,
);

/// The TMDB poster of a screening film.
String? posterPath(api.ScreeningFilm film) => film.posterPath;
