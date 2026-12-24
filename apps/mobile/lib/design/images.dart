/// The TMDB image sizes the app asks for (posters `w185`/`w342`, backdrops `w780`, people
/// `w185`). The web has the same helper (`apps/web/src/design/images.ts`).
enum TmdbSize { w92, w154, w185, w342, w500, w780, h632, original }

/// The TMDB image for [path] (`/abc.jpg`, as the API gives it) at [size], or null without one.
String? tmdbImage(String? path, {TmdbSize size = TmdbSize.w342}) =>
    path == null || path.isEmpty
    ? null
    : 'https://image.tmdb.org/t/p/${size.name}$path';
