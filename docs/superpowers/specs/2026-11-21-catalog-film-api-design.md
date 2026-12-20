# Catalog film API design

- **Date:** 2026-11-21
- **Author:** @akifdundar (catalog owner)
- **Plan:** T-05, WBS-5.2; FR-05.3–FR-05.7, FR-05.10, FR-05.11, FR-05.14; NFR-21, NFR-28
- **Reviewers:** @eemreyazc (country setting in identity), @cigdemahmet27 and
  @itu-itis23-ciftcia22 (web and mobile clients)

## 1. Scope

The public HTTP routes behind the search, film and person screens (`SEARCH`, `FILM`, `PERSON`
in `design/`). Guests and logged-in users get the same answers, so every route is anonymous.

Not in this part: the nightly sync and the 30-day clean-up of film details (FR-05.2, FR-05.14,
WBS-6.1), the "Coming Soon" routes (WBS-6.1), and the screens themselves (WBS-5.3, WBS-5.4).

## 2. Routes

| Route                  | Answer                                               | Requirements                         |
| ---------------------- | ---------------------------------------------------- | ------------------------------------ |
| `GET /api/films`       | One page of film cards matching a search and filters | FR-05.5, FR-05.6                     |
| `GET /api/people`      | People matching a name                               | FR-05.5                              |
| `GET /api/films/{id}`  | The film page, with "Where to watch" for one country | FR-05.3, FR-05.7, FR-05.11, FR-05.14 |
| `GET /api/people/{id}` | The person page with the filmography                 | FR-05.4                              |
| `GET /api/genres`      | Every genre, for the filter menu                     | FR-05.6                              |

An unknown film or person id answers `404 not_found` (UC-05.1 E2). Invalid parameters answer
`422 validation`.

### 2.1 `GET /api/films`

| Parameter              | Meaning                                                                                                                                                                                                                     |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `q`                    | Optional text, trimmed, at most 100 characters. Matches the title or the original title, by substring or by trigram similarity (typos), case-insensitively. One character matches a whole title, two the start of a word.   |
| `genre`                | Optional TMDB genre id; repeat it or comma-separate (`28,878`), at most 10. A film matches when it has **any** selected genre (changed 2026-12-15 to the design, UI-117); `genre_match=all` asks for every one (BG-CAT-04). |
| `year_from`, `year_to` | Optional release years (primary release date); one of them gives an open range, both equal give a single year.                                                                                                              |
| `director`, `actor`    | Optional person id. Matches films where the person has a `Director` crew credit / a cast credit. Covers only films whose details are stored (requirements, T-05 note).                                                      |
| `page`                 | 1 to 50, default 1. 20 films per page.                                                                                                                                                                                      |

Order: with `q`, the best match first (similarity, then popularity); without `q`, the most
popular first. The answer is `{ films: [FilmCard], page, has_more }`.

`FilmCard`: `id`, `title`, `original_title`, `release_year`, `poster_path`, `genres` (names).
It reads only `catalog.films`, so it works for every film in the catalogue (FR-05.13).

**Load (amended 2026-12-15, SR-26, #279).** One or two characters are in nearly every title and the
trigram indexes do not help there, hence the rule above (on 100,000 films `q=a` took about 250 ms,
a normal word 9 ms). At most 3 searches (films and people together) run at once, so they never
take all 10 connections of the API; one that gets no place within 2 seconds answers
`429 rate_limited`. One address may search 600 times a minute (`services/api/src/limits.rs`).

### 2.2 `GET /api/people`

`q` is required (trimmed, 1 to 100 characters) and matches names like `q` in §2.1. At most 20 people, the best match first, then
the most popular. `PersonCard`: `id`, `name`, `profile_path`, `known_for_department`.

### 2.3 `GET /api/films/{id}?country=TR`

`country` is an ISO 3166-1 code (two capital letters), default `TR`. The catalog does not know
who is asking: the client sends the country. A guest's client sends `TR`; a logged-in user's
client sends the country of their account (§4).

```
FilmPage {
  film: FilmSummary,                // title, original title, year, poster, genres, runtime, directors
  details: FilmDetails | null,      // null: details cannot be loaded right now (NFR-21)
}
FilmDetails {
  overview, backdrop_path,
  cast: [CastMember { id, name, character, profile_path }],   // main cast, billing order, at most 15
  platforms: [Platform { key, name, search_url }],           // §3; empty → hide "Where to watch"
}
```

The TMDB and JustWatch attributions are fixed texts in the clients (NFR-28).

**Details on first opening (FR-05.14).** When the film has no `catalog.film_details` row, the
service fetches it from TMDB, stores it as non-permanent details in one transaction (the
existing `store::save_details` upsert) and answers with it. It answers with `details: null`
instead of an error when:

- TMDB does not answer within **5 seconds** (the import client's retries would wait up to a
  minute; the request does not);
- TMDB fails or does not know the film;
- **30 fetches** were already started this minute by all users together, or **10** by this client
  (an IPv4 address or an IPv6 /64; kept in memory). This keeps us inside TMDB's rate limit, and
  one client cannot use up the fetches of everyone. Provisional numbers;
- the last fetch of this film failed less than **10 minutes** ago, or TMDB answered less than
  **a day** ago that it does not know the film (`catalog.films.details_retry_at`).

A later opening tries again. Opening a film with stored details never calls TMDB.

**Clean-up.** The limits bound the rate of the fetches, not their total: 30 a minute are 43,200 a
day. Every hour `jobs::evict_unviewed_details` trims non-permanent details not viewed for 30
days, and those viewed longest ago while more than **10,000** films have them, with the people
left without credits. Trimming deletes the overview, backdrop, cast, other crew and providers. The
runtime and the directors stay, one small row per film: profile's yearly statistics (FR-08.8) and the
end of a Movie Night read them through `summaries` long after anyone opened the page. (Amended 2026-12-15, SR-11, #264: before that the clean-up was not built,
failures were not remembered and the 30 fetches were not shared out.)

**Views.** Opening a film with non-permanent details sets `last_viewed_at` to now, at most once
a day per film (`UPDATE ... WHERE last_viewed_at < now() - interval '1 day'`), so the clean-up
keeps films people still open.

### 2.4 `GET /api/people/{id}`

`Person`: `id`, `name`, `biography`, `profile_path`, `birthday`, `deathday`, `directed` and
`acted` (film cards, newest release first, at most 300 each; `acted` also has `character`). A
person is in the catalogue only through stored credits, so the filmography lists the films whose
details are stored (requirements, T-05 note).

The film credits carry no biography or dates, so the person page fetches them from TMDB
(`/person/{id}`) the first time it is opened, with the same timeout, limits and wait after a failure as the
film details, and stores them once (`catalog.people.details_fetched_at`, new migration). Until
then, or when TMDB fails, they are empty. Only people already in the catalogue are fetched.

### 2.5 `GET /api/genres`

`[{ id, name }]`, by name.

## 3. Platforms (decision)

> **Changed by BG-CAT-08** (`docs/backend-gaps/catalog.md`, decision 4 of `docs/backend-gaps/README.md`,
> 2026-12-16): the stream / rent / buy grouping is back, so FR-05.7's grouping is met again, and
> **MUBI** joined the list as the sixth platform (`key` `mubi`, shown last). Each platform is still
> listed once; its `kinds` say how it is offered (stream, rent, buy) and `logo_path` is the TMDB logo
> of its main provider. MUBI's search template was checked on the website (2026-12-17). The text below
> is the first version's decision; other providers are still left out.

**Only five platforms are shown: Netflix, Prime Video, Disney+, Apple TV and HBO Max.** Other
providers in TMDB's data are left out. There is **no grouping** into stream, rent and buy: the
film page shows one icon per platform where the film is available in the country, and the
platform's own page shows how.

This narrows FR-05.7, which asks for every platform grouped as stream, rent and buy. Reasons:
these five cover what our users watch in Turkey, a fixed list lets every icon open a search on
the platform (FR-05.8, FR-05.9), and the grouping adds screen space without helping the choice.
The requirement text follows in the requirements fixes.

- TMDB splits some platforms into several providers (Apple TV+ and Apple TV, Amazon Prime
  Video and Amazon Video, Netflix with and without ads). `domain::Platform::from_provider_name` maps
  TMDB's provider **names** to the five `key`s (`netflix`, `prime_video`, `disney_plus`,
  `apple_tv`, `hbo_max`), so each platform appears once. Names are used instead of ids because
  one platform has several ids and the names are stable. Amazon and Apple "channels" (other
  services sold through those stores) are left out. The clients show their own icon per `key`.
- `search_url` is built from a fixed template per platform with the film's title
  (URL-encoded), for example `https://www.netflix.com/search?q=Inception`. The Disney+ and HBO Max
  templates are still to be checked by hand on the platforms' websites. The mobile app opens the platform's app on the
  same link where the platform supports it (FR-05.9).
- `catalog.film_providers` keeps storing every provider (the importer is unchanged), so the
  list can grow without a re-import.

## 4. Country setting (identity)

FR-05.10 needs each user's country, kept across devices. It belongs to the user's account, so
**identity** stores it (requested from @eemreyazc): a `country` column on the user (default
`TR`, two capital letters), a route to change it in the settings, and `country` in `Me`. The
clients read it from `Me` and pass it to `GET /api/films/{id}`. Catalog and identity are both in
layer 1, so catalog does not ask identity; the parameter keeps them independent.

## 5. Security pass

- **Input:** every parameter is validated in `domain.rs` (lengths, ranges, country format, page
  cap); the search text is a bound parameter, also inside `ILIKE` (escaped `%` and `_`).
- **Access:** all routes are public catalogue data; nothing depends on the viewer.
- **Abuse:** pages are capped (50 × 20 films, 20 people); on-demand TMDB fetches are limited
  (§2.3); TMDB is called with the bearer token only from `tmdb.rs` (SEC-82).
- **Data:** no personal data; errors from TMDB are logged without the token or URL.

## 6. Tests

- `domain.rs`: parameter validation, the provider-id → platform map, `search_url` encoding.
- `crates/catalog/tests/film_api.rs` (`#[sqlx::test]`, TMDB mocked with `wiremock`): search by
  full and partial title and by a typo; each filter and a combination with `q`; paging and
  `has_more`; person search; film page with stored details (no TMDB call); first opening
  fetches and stores once; TMDB down, slow (> 5 s) and over the limit give `details: null`;
  platforms only from the five, one per platform, none for another country; `last_viewed_at`
  updated at most once a day; person page filmography order; unknown ids are `NotFound`.
- `services/api/tests/catalog_http.rs`: the routes answer without a token, `404` and `422`
  follow the error contract.
