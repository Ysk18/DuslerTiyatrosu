import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';

import '../../api/generated/catalog/models/film_card_dto.dart';
import '../../api/generated/catalog/models/film_page_dto.dart';
import '../../api/generated/profile/models/profile_film_card.dart';
import '../../app/app_scope.dart';
import '../../core/api/api_error.dart';

/// The clock of the profile screens ("today" for the log date, the diary's months); tests
/// replace it.
DateTime Function() profileClock = DateTime.now;

/// What a read gave. [hidden]: the API answered `404`, which means "does not exist" and "you
/// may not see it" alike (FR-02.5): the screens never tell the two apart.
sealed class Load<T> {
  const Load();
}

final class Loading<T> extends Load<T> {
  const Loading();
}

final class Hidden<T> extends Load<T> {
  const Hidden();
}

final class Failed<T> extends Load<T> {
  const Failed(this.error);

  final ApiError error;
}

final class Ready<T> extends Load<T> {
  const Ready(this.data);

  final T data;
}

/// Runs [call] and sorts its answer into [Load].
Future<Load<T>> load<T>(Future<T> Function() call) async {
  try {
    return Ready(await call());
  } on DioException catch (error) {
    final apiError = ApiError.from(error);
    return apiError.status == 404 ? Hidden<T>() : Failed<T>(apiError);
  }
}

/// The [ApiError] of a failed call, or a generic one for anything else.
ApiError apiErrorOf(Object error) => error is DioException
    ? ApiError.from(error)
    : const ApiError(
        status: null,
        code: 'unknown',
        message: 'Something went wrong. Try again.',
      );

/// When a `429` lets the user try again, for a button's rate-limited state.
DateTime? retryAt(ApiError error) => error.status == 429
    ? profileClock().add(error.retryAfter ?? const Duration(seconds: 30))
    : null;

/// The signed-in user's username: the session's account, else `GET /api/auth/me` (kept in the
/// session for the next screen).
Future<String> myUsername(BuildContext context) async {
  final scope = AppScope.of(context);
  final known = scope.session.me;
  if (known != null) return known.username;
  final me = await scope.api.auth.me();
  scope.session.updateMe(me);
  return me.username;
}

/// The signed-in user's username if the session already knows it.
String? knownUsername(BuildContext context) =>
    AppScope.maybeOf(context)?.session.me?.username;

bool sameUser(String a, String b) => a.toLowerCase() == b.toLowerCase();

/// The refusal of a text by the content filter ("This text links to a blocked site.") as the
/// reason part of "This review can't be saved yet: {reason}." (`copy.md`).
String refusalReason(String message) {
  var reason = message.trim();
  if (reason.endsWith('.')) reason = reason.substring(0, reason.length - 1);
  if (reason.startsWith('This text ')) {
    reason = 'it ${reason.substring('This text '.length)}';
  } else if (reason.isNotEmpty) {
    reason = reason[0].toLowerCase() + reason.substring(1);
  }
  return reason;
}

/// A refusal the user can fix by editing (`validation`, `conflict`): the API's own reason.
bool isRefusal(ApiError error) =>
    error.code == 'validation' ||
    error.status == 422 ||
    (error.status == 400 && error.code != 'unknown');

// ── Films ──

/// The film a screen works on, from whatever card the caller had.
class FilmRef {
  const FilmRef({
    required this.id,
    required this.title,
    this.year,
    this.posterPath,
    this.director,
  });

  factory FilmRef.fromProfile(ProfileFilmCard card) => FilmRef(
    id: card.id,
    title: card.title,
    year: card.releaseYear,
    posterPath: card.posterPath,
    director: card.directors.isEmpty ? null : card.directors.first.name,
  );

  factory FilmRef.fromCatalog(FilmCardDto card) => FilmRef(
    id: card.id,
    title: card.title,
    year: card.releaseYear,
    posterPath: card.posterPath,
  );

  /// The film to log or review from a route's `extra`: a [FilmRef], a profile or catalog card
  /// or the film page's answer; anything else is no film.
  static FilmRef? fromExtra(Object? extra) => switch (extra) {
    final FilmRef film => film,
    final ProfileFilmCard card => FilmRef.fromProfile(card),
    final FilmCardDto card => FilmRef.fromCatalog(card),
    final FilmPageDto page => FilmRef(
      id: page.film.id,
      title: page.film.title,
      year: page.film.releaseYear,
      posterPath: page.film.posterPath,
      director: page.film.directors.isEmpty
          ? null
          : page.film.directors.first.name,
    ),
    _ => null,
  };

  final int id;
  final String title;
  final int? year;
  final String? posterPath;
  final String? director;

  ProfileFilmCard toCard() => ProfileFilmCard(
    directors: const [],
    id: id,
    title: title,
    releaseYear: year,
    posterPath: posterPath,
    turkishDate: false,
  );
}

// ── Dates ──

const _months = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];
const _weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

String monthName(int month) => _months[month - 1];
String shortMonth(int month) => _months[month - 1].substring(0, 3);
String weekdayName(DateTime day) => _weekdays[day.weekday - 1];

/// `2026-11-13` → the day (local, no time).
DateTime parseDay(String text) {
  final parts = text.split('-').map(int.parse).toList();
  return DateTime(parts[0], parts[1], parts[2]);
}

/// The API's day: `YYYY-MM-DD`.
String dayText(DateTime day) =>
    '${day.year.toString().padLeft(4, '0')}-'
    '${day.month.toString().padLeft(2, '0')}-'
    '${day.day.toString().padLeft(2, '0')}';

DateTime today() {
  final now = profileClock();
  return DateTime(now.year, now.month, now.day);
}

/// "13 Nov 2026".
String longDate(DateTime day) =>
    '${day.day} ${shortMonth(day.month)} ${day.year}';

/// "Today", "Yesterday" or "Fri 13 Nov" (with the year when it is not this year).
String watchDate(DateTime day) {
  final now = today();
  if (day == now) return 'Today';
  if (day == now.subtract(const Duration(days: 1))) return 'Yesterday';
  final base = '${weekdayName(day)} ${day.day} ${shortMonth(day.month)}';
  return day.year == now.year ? base : '$base ${day.year}';
}

/// Today in Istanbul, the day "Coming soon" is decided by (BG-PROF-04): Turkey keeps UTC+3
/// all year.
DateTime todayInIstanbul() {
  final now = profileClock().toUtc().add(const Duration(hours: 3));
  return DateTime(now.year, now.month, now.day);
}

/// An unreleased film's release day and whether it is the worldwide date (not the Turkish one).
class ComingSoon {
  const ComingSoon(this.day, {required this.worldwide});

  final DateTime day;
  final bool worldwide;

  /// "12 Dec".
  String get short => '${day.day} ${shortMonth(day.month)}';

  /// "12 Dec 2026".
  String get long => longDate(day);
}

/// The release of a film still to come, or `null` for a released film or one without a date
/// (BG-PROF-04, UI-161): a film released today in Istanbul is out.
ComingSoon? comingSoon(ProfileFilmCard film) {
  final text = film.releaseDate;
  if (text == null || !RegExp(r'^\d{4}-\d{2}-\d{2}$').hasMatch(text)) {
    return null;
  }
  final day = parseDay(text);
  if (!day.isAfter(todayInIstanbul())) return null;
  return ComingSoon(day, worldwide: !film.turkishDate);
}

/// A section's number of items over all pages (BG-PROF-03): the page's [total] when it is
/// known, else what is shown when that is everything. A total of 0 (or one smaller than what
/// is shown) next to items is the contract placeholder, not a number: `null` then, unless the
/// shown items are all there are.
int? knownTotal(int total, {required int shown, required bool hasMore}) {
  if (total > 0 && total >= shown) return total;
  if (!hasMore) return shown;
  return null;
}

/// "4.5" or "4".
String stars(num value) => value == value.roundToDouble()
    ? value.toStringAsFixed(0)
    : value.toString();

/// "1 film", "18 films".
String countOf(int n, String one, [String? many]) =>
    '$n ${n == 1 ? one : (many ?? '${one}s')}';

/// A future the screen does not wait for.
void later(Future<void> future) => unawaited(future);
