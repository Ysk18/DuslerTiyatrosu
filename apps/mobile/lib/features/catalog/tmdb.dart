/// TMDB's image CDN. The API gives image paths (`/abc.jpg`); posters and photos are never
/// stored by us (NFR-29).
const _tmdbImages = 'https://image.tmdb.org/t/p';

/// The URL of a TMDB image at a TMDB size (`w185`, `w342`, `w780`), or `null` without a path.
String? tmdbImage(String? path, String size) =>
    path == null || path.isEmpty ? null : '$_tmdbImages/$size$path';

final _digits = RegExp(r'^\d{1,15}$');

/// A TMDB id from an address segment: digits only, so `/film/past-lives` never reaches the API.
int? parseTmdbId(String raw) {
  if (!_digits.hasMatch(raw)) return null;
  final id = int.parse(raw);
  return id > 0 ? id : null;
}

/// `106` → `1 h 46 min`.
String formatRuntime(int minutes) {
  final hours = minutes ~/ 60;
  final rest = minutes % 60;
  if (hours == 0) return '$rest min';
  return rest == 0 ? '$hours h' : '$hours h $rest min';
}
