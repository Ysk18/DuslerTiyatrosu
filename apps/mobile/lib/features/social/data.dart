import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/paths.dart';
import '../../core/api/api_error.dart';

/// Shared rules of the social area's screens (twins, verified account, notifications).

const _months = [
  'Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', //
  'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec',
];
const _weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

/// `13 Nov 2026` in the device's time zone (UI-155: never shifted to UTC).
String shortDate(DateTime at, {bool year = true}) {
  final local = at.toLocal();
  final day = '${local.day} ${_months[local.month - 1]}';
  return year ? '$day ${local.year}' : day;
}

DateTime _day(DateTime at) => DateTime(at.year, at.month, at.day);

/// A recent time as `copy.md` writes it: "now", "5 min", "2 h" today, "Yesterday", a weekday
/// this week, then "3 Nov" (with the year when it is another year).
String relativeTime(DateTime time, [DateTime? now]) {
  final at = time.toLocal();
  final current = (now ?? DateTime.now()).toLocal();
  final ago = current.difference(at);
  if (ago.inSeconds < 60) return 'now';
  if (ago.inMinutes < 60) return '${ago.inMinutes} min';
  final days = _day(current).difference(_day(at)).inDays;
  if (days <= 0) return '${ago.inHours} h';
  if (days == 1) return 'Yesterday';
  if (days < 7) return _weekdays[at.weekday - 1];
  return shortDate(at, year: at.year != current.year);
}

/// How long ago, read after "Sent": "2 h ago", "3 days ago", "2 weeks ago".
String sentAgo(DateTime time, [DateTime? now]) {
  final ago = (now ?? DateTime.now()).difference(time);
  if (ago.inMinutes < 1) return 'just now';
  if (ago.inHours < 1) return '${ago.inMinutes} min ago';
  if (ago.inDays < 1) return '${ago.inHours} h ago';
  if (ago.inDays == 1) return 'yesterday';
  if (ago.inDays < 7) return '${ago.inDays} days ago';
  if (ago.inDays < 35) {
    final weeks = ago.inDays ~/ 7;
    return '$weeks week${weeks == 1 ? '' : 's'} ago';
  }
  return 'on ${shortDate(time)}';
}

/// "4 shared favorites" for a twin.
/// What a card calls a user: the display name, else the username (BG-SOC-02).
String nameOf(api.UserCard user) {
  final shown = user.displayName?.trim();
  return shown == null || shown.isEmpty ? user.username : shown;
}

/// "@deniz · [rest]" when the name shown is a display name, else [rest] (BG-SOC-02).
String withHandle(api.UserCard user, String rest) =>
    nameOf(user) == user.username ? rest : '@${user.username} · $rest';

/// "You both rated 23 films; you agree on most of them." (BG-SOC-03): the second half only when
/// more than half of those films are rated within a star; `null` without the counts (a hidden
/// diary, or the contract placeholder).
String? bothRatedLine(api.TwinDetail twin) {
  final both = twin.bothRated;
  if (both == null || both == 0) return null;
  final agreed = twin.agreed;
  final most = agreed != null && agreed * 2 > both;
  return 'You both rated $both film${both == 1 ? '' : 's'}'
      '${most ? '; you agree on most of them' : ''}.';
}

String sharedFavorites(int count) => count == 0
    ? 'No shared favorites yet'
    : '$count shared favorite${count == 1 ? '' : 's'}';

/// The message to show for [error]: the API's words for the user, or [fallback].
String failureText(Object error, String fallback) {
  if (error is! DioException) return fallback;
  final failure = ApiError.from(error);
  if (failure.isNetwork) {
    return "Couldn't reach Solaris. Check your connection.";
  }
  if (failure.status == 429) {
    return 'Too many at once. Wait a moment, then try again.';
  }
  return fallback;
}

/// The API's `404`: the thing is gone or hidden from the viewer.
bool isNotFound(Object error) =>
    error is DioException && ApiError.from(error).status == 404;

/// What the match routes say went wrong, in the twins area's words.
String relationError(Object error, String username) {
  if (error is! DioException) {
    return 'Something went wrong. Please try again in a moment.';
  }
  final failure = ApiError.from(error);
  return switch (failure.status) {
    null => "Couldn't reach Solaris. Check your connection and try again.",
    409 => "You've already sent $username a request, or you're matched.",
    429 => "You've sent a lot of match requests today. Try again later.",
    404 => 'This request is no longer there.',
    _ => 'Something went wrong. Please try again in a moment.',
  };
}

/// How long a tapped notification waits for "it is gone" before its target opens.
const openWait = Duration(milliseconds: 300);

/// Whether the target of a tapped notification can open: false only when [marked] answers in
/// time that it is gone. On a slow network the target opens and says so itself.
Future<bool> canOpen(Future<bool> marked) =>
    marked.timeout(openWait, onTimeout: () => true);

/// Where a notification is acted on (UI-031: every kind with a target opens it), or `null` when
/// nothing is left to open (a removal, a reviewed report).
String? targetOf(api.NotificationView notification) {
  final target = notification.targetId;
  switch (notification.kind) {
    case api.NotificationKind.matchRequested:
      return Paths.twins('requests');
    case api.NotificationKind.matchApproved:
      return Paths.twins('matches');
    case api.NotificationKind.directMessage:
    case api.NotificationKind.roomModerator:
    case api.NotificationKind.roomOwner:
    case api.NotificationKind.spoilerMarked:
      return Paths.room(notification.room ?? target);
    case api.NotificationKind.verificationApproved:
    case api.NotificationKind.verificationRejected:
    case api.NotificationKind.verificationRevoked:
      return Paths.verified;
    case api.NotificationKind.releaseReminder:
      final film = notification.film;
      return film == null ? null : Paths.film(film);
    case api.NotificationKind.removedFromRoom:
    case api.NotificationKind.contentRemoved:
    case api.NotificationKind.reportReviewed:
      return null;
    default:
      return switch (notification.targetKind) {
        'movie_night' => Paths.night(target),
        'film_event' => Paths.event(target),
        _ => null,
      };
  }
}

/// The icon of a kind when no person did it (C-NOTIF-ROW).
IconData iconOf(api.NotificationKind kind) => switch (kind) {
  api.NotificationKind.roomModerator ||
  api.NotificationKind.roomOwner => Symbols.shield_person_rounded,
  api.NotificationKind.removedFromRoom => Symbols.logout_rounded,
  api.NotificationKind.contentRemoved => Symbols.gavel_rounded,
  api.NotificationKind.reportReviewed => Symbols.flag_rounded,
  api.NotificationKind.nightCreated => Symbols.event_rounded,
  api.NotificationKind.voteReminder ||
  api.NotificationKind.nightPickNeeded => Symbols.how_to_vote_rounded,
  api.NotificationKind.nightDecided => Symbols.emoji_events_rounded,
  api.NotificationKind.nightLive => Symbols.play_circle_rounded,
  api.NotificationKind.nightChanged ||
  api.NotificationKind.eventChanged => Symbols.edit_calendar_rounded,
  api.NotificationKind.nightCancelled ||
  api.NotificationKind.eventCancelled => Symbols.event_busy_rounded,
  api.NotificationKind.eventReminder => Symbols.confirmation_number_rounded,
  api.NotificationKind.verificationApproved ||
  api.NotificationKind.verificationRejected ||
  api.NotificationKind.verificationRevoked => Symbols.verified_rounded,
  api.NotificationKind.releaseReminder => Symbols.movie_rounded,
  api.NotificationKind.spoilerMarked => Symbols.visibility_off_rounded,
  _ => Symbols.notifications_rounded,
};

/// Removals and refusals show their icon in the danger colour.
bool isDanger(api.NotificationKind kind) =>
    kind == api.NotificationKind.contentRemoved ||
    kind == api.NotificationKind.removedFromRoom ||
    kind == api.NotificationKind.verificationRevoked ||
    kind == api.NotificationKind.nightCancelled ||
    kind == api.NotificationKind.eventCancelled;

enum NoticeGroup { today, thisWeek, earlier }

const groupLabels = {
  NoticeGroup.today: 'Today',
  NoticeGroup.thisWeek: 'This week',
  NoticeGroup.earlier: 'Earlier',
};

/// The heading a notification falls under, in the device's time zone.
NoticeGroup groupOf(DateTime time, [DateTime? now]) {
  final at = time.toLocal();
  final current = (now ?? DateTime.now()).toLocal();
  if (_day(at) == _day(current)) return NoticeGroup.today;
  return current.difference(at).inDays < 7
      ? NoticeGroup.thisWeek
      : NoticeGroup.earlier;
}

/// The four kinds of account (FR-03.1), with the design's texts.
class AccountTypeInfo {
  const AccountTypeInfo(
    this.type,
    this.label,
    this.description,
    this.icon,
    this.testId,
  );

  final api.AccountType type;
  final String label;
  final String description;
  final IconData icon;
  final String testId;
}

const accountTypes = [
  AccountTypeInfo(
    api.AccountType.filmClub,
    'Film club',
    'Student and community clubs that screen and discuss films.',
    Symbols.groups_rounded,
    'film-club',
  ),
  AccountTypeInfo(
    api.AccountType.independentCinema,
    'Independent cinema',
    'Cinemas and screening venues with their own programme.',
    Symbols.theaters_rounded,
    'independent-cinema',
  ),
  AccountTypeInfo(
    api.AccountType.festival,
    'Festival',
    'Film festivals and their programming teams.',
    Symbols.festival_rounded,
    'festival',
  ),
  AccountTypeInfo(
    api.AccountType.critic,
    'Critic',
    'Critics who publish reviews in print, online or on air.',
    Symbols.rate_review_rounded,
    'critic',
  ),
];

String accountTypeLabel(api.AccountType type) =>
    accountTypes.firstWhere((info) => info.type == type).label;

/// The link as it is sent: `https://` in front when no scheme was typed (UI-151), or null when
/// it is not a web address with a host that has a dot.
String? normalisedLink(String text) {
  final trimmed = text.trim();
  if (trimmed.isEmpty || trimmed.contains(RegExp(r'\s'))) return null;
  final withScheme = RegExp(r'^[a-zA-Z][a-zA-Z0-9+.-]*://').hasMatch(trimmed)
      ? trimmed
      : 'https://$trimmed';
  final uri = Uri.tryParse(withScheme);
  if (uri == null || !(uri.scheme == 'https' || uri.scheme == 'http')) {
    return null;
  }
  if (!uri.host.contains('.')) return null;
  return withScheme;
}

/// "kadikoyfilmclub.org" for "https://kadikoyfilmclub.org/".
String shownLink(String link) => link
    .replaceFirst(RegExp(r'^https?://'), '')
    .replaceFirst(RegExp(r'/$'), '');

/// The description's length in code points after trimming (`runes`, as the server's
/// `chars().count()` and the web's `[...text]`), so the three agree (BG-SOC-06, UI-151): 20–500.
const descriptionMin = 20;
const descriptionLimit = 500;

/// Whether [description] is longer than the server takes: a text kept from an application sent
/// before the 500 limit.
bool descriptionTooLong(String description) =>
    description.trim().runes.length > descriptionLimit;

/// Whether [description] is shorter than the server takes, so the form says it before sending,
/// like the web (#459).
bool descriptionTooShort(String description) =>
    description.trim().runes.length < descriptionMin;
