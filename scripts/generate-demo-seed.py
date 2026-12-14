#!/usr/bin/env python3
"""Writes the demo seed files in db/seed/ (WBS-17.4, R-05).

The output is deterministic: run it again after changing the lists below and commit the
regenerated .sql files. Never edit those files by hand.

    python3 scripts/generate-demo-seed.py

Taste clusters: every extra demo user (demo01..demo24) belongs to one cluster, rates most of its
films highly and a few films of the other clusters low, so matching (film twins) and
recommendations have something real to find in the demo. The named accounts of
010_identity_users.sql take the recommender's demo ratings instead (NAMED_RATINGS). Ratings,
diary entries and watchlists need profile's tables (#54).

Checked by services/api/tests/demo_seed.rs.
"""

import json
from datetime import date, timedelta
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SEED = ROOT / "db" / "seed"

# Same hash as db/seed/010_identity_users.sql: password `solaris-demo-2026`.
PASSWORD_HASH = (
    "$argon2id$v=19$m=19456,t=2,p=1$rztpejoSJCwy1mIXGzhN3A"
    "$hUcq0FQGNjf9tVeTYfJFdoBLdUMb0Q07axs9zLJhg08"
)

# TMDB ids checked against Wikidata (property P4947, TMDB movie id) on 2026-11-21.
# (id, title, original title, release date, TMDB genre ids)
CLUSTERS = {
    "scifi": [
        (27205, "Inception", "Inception", "2010-07-15", [28, 878, 12]),
        (157336, "Interstellar", "Interstellar", "2014-11-05", [12, 18, 878]),
        (603, "The Matrix", "The Matrix", "1999-03-31", [28, 878]),
        (78, "Blade Runner", "Blade Runner", "1982-06-25", [878, 18, 53]),
        (335984, "Blade Runner 2049", "Blade Runner 2049", "2017-10-04", [878, 18]),
        (438631, "Dune", "Dune", "2021-09-15", [878, 12]),
        (329865, "Arrival", "Arrival", "2016-11-10", [18, 878, 9648]),
        (264660, "Ex Machina", "Ex Machina", "2015-01-21", [18, 878]),
        (348, "Alien", "Alien", "1979-05-25", [27, 878]),
        (76341, "Mad Max: Fury Road", "Mad Max: Fury Road", "2015-05-13", [28, 12, 878]),
    ],
    "drama": [
        (238, "The Godfather", "The Godfather", "1972-03-14", [18, 80]),
        (278, "The Shawshank Redemption", "The Shawshank Redemption", "1994-09-23", [18, 80]),
        (424, "Schindler's List", "Schindler's List", "1993-12-15", [18, 36, 10752]),
        (13, "Forrest Gump", "Forrest Gump", "1994-06-23", [35, 18, 10749]),
        (389, "12 Angry Men", "12 Angry Men", "1957-04-10", [18]),
        (496243, "Parasite", "기생충", "2019-05-30", [35, 53, 18]),
        (244786, "Whiplash", "Whiplash", "2014-10-10", [18, 10402]),
        (497, "The Green Mile", "The Green Mile", "1999-12-10", [14, 18, 80]),
        (194, "Amélie", "Le Fabuleux Destin d'Amélie Poulain", "2001-04-25", [35, 10749]),
        (11216, "Cinema Paradiso", "Nuovo Cinema Paradiso", "1988-11-17", [18, 10749]),
    ],
    "horror": [
        (694, "The Shining", "The Shining", "1980-05-23", [27, 53]),
        (539, "Psycho", "Psycho", "1960-06-22", [27, 53, 9648]),
        (1091, "The Thing", "The Thing", "1982-06-25", [27, 9648, 878]),
        (419430, "Get Out", "Get Out", "2017-02-24", [9648, 53, 27]),
        (493922, "Hereditary", "Hereditary", "2018-06-07", [27, 9648, 53]),
        (310131, "The Witch", "The Witch", "2015-01-27", [27, 18, 14]),
        (807, "Se7en", "Se7en", "1995-09-22", [80, 9648, 53]),
        (274, "The Silence of the Lambs", "The Silence of the Lambs", "1991-02-14", [80, 18, 53]),
        (270303, "It Follows", "It Follows", "2015-02-04", [27, 9648, 53]),
        (9552, "The Exorcist", "The Exorcist", "1973-12-26", [27]),
    ],
    "animation": [
        (129, "Spirited Away", "千と千尋の神隠し", "2001-07-20", [16, 10751, 14]),
        (862, "Toy Story", "Toy Story", "1995-11-22", [16, 12, 10751, 35]),
        (14160, "Up", "Up", "2009-05-28", [16, 35, 10751, 12]),
        (10681, "WALL·E", "WALL·E", "2008-06-22", [16, 10751, 878]),
        (354912, "Coco", "Coco", "2017-10-27", [10751, 16, 14]),
        (372058, "Your Name.", "君の名は。", "2016-08-26", [16, 10749, 18]),
        (128, "Princess Mononoke", "もののけ姫", "1997-07-12", [12, 14, 16]),
        (8587, "The Lion King", "The Lion King", "1994-06-15", [10751, 16, 18]),
        (2062, "Ratatouille", "Ratatouille", "2007-06-28", [16, 35, 10751]),
        (150540, "Inside Out", "Inside Out", "2015-06-09", [16, 10751, 12, 18, 35]),
    ],
}

# The accounts of db/seed/010_identity_users.sql (ada, baran, cem, deniz, ece, firat) get the
# recommender's demo ratings, so the demo shows the twins its tests check
# (crates/recommender/tests/demo_twins.rs: ada and deniz, baran and cem).
NAMED_RATINGS = ROOT / "crates" / "recommender" / "fixtures" / "demo_ratings.json"

# The films of those ratings that no cluster has. TMDB ids, titles and genres checked on
# themoviedb.org, dates as Wikidata's earliest publication date (P577), on 2026-12-02.
# (id, title, original title, release date, TMDB genre ids)
NAMED_FILMS = [
    (843, "In the Mood for Love", "花樣年華", "2000-05-20", [18, 10749]),
    (
        531428,
        "Portrait of a Lady on Fire",
        "Portrait de la jeune fille en feu",
        "2019-05-19",
        [18, 10749],
    ),
    (376867, "Moonlight", "Moonlight", "2016-09-02", [18]),
    (153, "Lost in Translation", "Lost in Translation", "2003-08-29", [18, 35, 10749]),
    (1398, "Stalker", "Сталкер", "1979-05-25", [878, 18]),
    (155, "The Dark Knight", "The Dark Knight", "2008-07-18", [28, 53, 80]),
    (245891, "John Wick", "John Wick", "2014-10-24", [28, 53]),
    (98, "Gladiator", "Gladiator", "2000-05-05", [28, 18, 12]),
    (680, "Pulp Fiction", "Pulp Fiction", "1994-05-21", [53, 80, 35]),
]

# Extra demo accounts demo01..demo24, six per cluster, ids ...000000000101 to ...000000000124.
DEMO_USERS_PER_CLUSTER = 6


def demo_users():
    """(id, username, cluster) of the extra demo accounts."""
    users = []
    for c, cluster in enumerate(CLUSTERS):
        for i in range(DEMO_USERS_PER_CLUSTER):
            n = c * DEMO_USERS_PER_CLUSTER + i + 1
            users.append((f"01900000-0000-7000-8000-{100 + n:012d}", f"demo{n:02d}", cluster))
    return users


def sql_text(value):
    return "'" + value.replace("'", "''") + "'"


HEADER = "-- Generated by scripts/generate-demo-seed.py (WBS-17.4). Do not edit by hand.\n"


def users_sql():
    rows = [
        f"    ({sql_text(uid)}, {sql_text(name + '@solaris.test')}, {sql_text(name)}, "
        f"{sql_text(PASSWORD_HASH)}, 'user', now())"
        for uid, name, _ in demo_users()
    ]
    return (
        HEADER
        + "-- Extra demo accounts for matching and recommendations (R-05). DEVELOPMENT ONLY.\n"
        + "-- Password of every account: solaris-demo-2026 (as in 010_identity_users.sql).\n"
        + "-- Taste clusters: demo01-06 sci-fi, demo07-12 drama, demo13-18 horror,\n"
        + "-- demo19-24 animation.\n\n"
        + "INSERT INTO identity.users (id, email, username, password_hash, role, email_verified_at) VALUES\n"
        + ",\n".join(rows)
        + "\nON CONFLICT (id) DO NOTHING;\n"
    )


def demo_popularity(rank):
    """Demo values, not TMDB's: (popularity, vote average, vote count) of the film at `rank`.

    Every film passes catalog's popular filter (at least 100 votes and an average of at least
    6.0), so the popular list, and the recommendations fallback with it (FR-10.4, NFR-22), is
    not empty before the TMDB import. The ranks interleave the clusters, so the top of the
    popular list mixes all four tastes.
    """
    return 100.0 - 2 * rank, round(8.4 - 0.15 * (rank % 10), 2), 5000 - 100 * rank


def films_sql():
    rows = []
    clusters = list(CLUSTERS.values())

    def row(film, rank):
        fid, title, original, released, genres = film
        genre_list = "{" + ",".join(str(g) for g in genres) + "}"
        popularity, average, votes = demo_popularity(rank)
        return (
            f"    ({fid}, {sql_text(title)}, {sql_text(original)}, '{released}', '{genre_list}',"
            f" {popularity}, {average}, {votes})"
        )

    for c, films in enumerate(clusters):
        for i, film in enumerate(films):
            rows.append(row(film, i * len(clusters) + c))
    # The named accounts' films come after the clusters' in the popular list.
    first = sum(len(films) for films in clusters)
    for k, film in enumerate(NAMED_FILMS):
        rows.append(row(film, first + k))
    return (
        HEADER
        + "-- Films the demo ratings refer to, before the TMDB import (WBS-5.1) runs. The importer\n"
        + "-- upserts the same TMDB ids with full data (posters, Turkish titles, popularity).\n"
        + "-- popularity, vote_average and vote_count are demo values, not TMDB's: they let the\n"
        + "-- popular list work before the import, which replaces them. They are written only\n"
        + "-- for films without TMDB data (no votes yet).\n\n"
        + "INSERT INTO catalog.films\n"
        + "    (id, title, original_title, release_date, genre_ids, popularity, vote_average, vote_count)\n"
        + "VALUES\n"
        + ",\n".join(rows)
        # A film already seeded without TMDB data (020) gets the demo values; an imported film
        # (with votes) keeps TMDB's.
        + "\nON CONFLICT (id) DO UPDATE SET\n"
        + "    popularity = EXCLUDED.popularity,\n"
        + "    vote_average = EXCLUDED.vote_average,\n"
        + "    vote_count = EXCLUDED.vote_count\n"
        + "WHERE catalog.films.vote_count = 0;\n"
    )


def named_accounts():
    """(id, username, {film id: rating}, film ids in the JSON's order) of the named accounts."""
    raw = json.loads(NAMED_RATINGS.read_text(encoding="utf-8"))
    order = [film["id"] for film in raw["films"]]
    return [
        (
            user["id"],
            user["username"],
            {int(film): rating for film, rating in raw["ratings"].get(user["username"], {}).items()},
            order,
        )
        for user in raw["users"]
    ]


# How a cluster rates its own films, by position in its list: the accounts of a cluster share
# this taste, with a small personal difference.
OWN_TASTE = [5.0, 5.0, 4.5, 4.5, 4.0, 4.0, 4.5, 5.0, 4.0, 3.5]


def cluster_ratings(c, i):
    """{film id: rating} of the i-th demo account of cluster c.

    It rates 8 of its cluster's 10 films as OWN_TASTE says and leaves out 2 (left for "For you"
    and its watchlist). It gives the first 3 films of every other cluster 1.5 to 2.5 stars, the
    same films as the rest of its cluster, so the clusters pull apart.
    """
    names = list(CLUSTERS)
    ratings = {}
    for j, film in enumerate(CLUSTERS[names[c]]):
        if j % 5 != i % 5:
            ratings[film[0]] = min(5.0, OWN_TASTE[j] + (0.5 if (i + j) % 5 == 0 else 0.0))
    for d, name in enumerate(names):
        if d != c:
            for j, film in enumerate(CLUSTERS[name][:3]):
                ratings[film[0]] = [1.5, 2.0, 2.5][(i + j + d) % 3]
    return ratings


def accounts():
    """(id, username, ratings, watchlist) of every demo account with profile data, in a fixed
    order. A watchlist holds two films the account has not rated."""
    result = []
    for uid, name, ratings, order in named_accounts():
        unrated = [film for film in order if film not in ratings]
        result.append((uid, name, ratings, unrated[:2]))
    names = list(CLUSTERS)
    for n, (uid, name, cluster) in enumerate(demo_users()):
        c, i = names.index(cluster), n % DEMO_USERS_PER_CLUSTER
        ratings = cluster_ratings(c, i)
        unrated = [film[0] for film in CLUSTERS[cluster] if film[0] not in ratings]
        result.append((uid, name, ratings, unrated[:2]))
    return result


# Diary dates fall between these two days, so the yearly statistics (2026) have data and
# nothing is logged after the seed was written.
FIRST_DAY = date(2026, 1, 3)
DAYS = 330


def diary(u, ratings):
    """[(film, watched on, rating, rewatch)] of account number u: one log per rated film on a
    fixed spread of days, and a rewatch of some five-star films three weeks later."""
    entries = []
    for k, (film, rating) in enumerate(sorted(ratings.items())):
        watched = FIRST_DAY + timedelta(days=(u * 37 + k * 23) % DAYS)
        entries.append((film, watched, rating, False))
        if rating == 5.0 and (u + k) % 3 == 0:
            again = min(watched + timedelta(days=21), FIRST_DAY + timedelta(days=DAYS - 1))
            entries.append((film, again, rating, True))
    return entries


def profile_sql():
    """The ratings, diary entries and watchlists, as one file per table."""
    ratings, entries, watchlist = [], [], []
    n = 0
    for u, (uid, _, given, wanted) in enumerate(accounts()):
        logs = diary(u, given)
        last = {}
        for film, watched, _, _ in logs:
            last[film] = max(last.get(film, watched), watched)
        for film, rating in sorted(given.items()):
            ratings.append(
                f"    ({sql_text(uid)}, {film}, {int(rating * 2)}, '{last[film]} 20:00:00+00')"
            )
        for k, (film, watched, rating, rewatch) in enumerate(sorted(logs, key=lambda e: e[1])):
            n += 1
            entries.append(
                f"    ('01900000-0000-7000-9000-{n:012d}', {sql_text(uid)}, {film}, '{watched}',"
                f" {int(rating * 2)}, {'true' if rewatch else 'false'},"
                f" '{watched} 21:00:{k % 60:02d}+00')"
            )
        for k, film in enumerate(wanted):
            watchlist.append(f"    ({sql_text(uid)}, {film}, '2026-11-28 18:0{k}:00+00')")

    note = (
        HEADER
        + "-- Demo profile data for matching and recommendations (R-05). DEVELOPMENT ONLY.\n"
        + "-- ada, baran, cem, deniz, ece and firat have the recommender's demo ratings\n"
        + "-- (crates/recommender/fixtures/demo_ratings.json); demo01..demo24 rate their cluster.\n"
        + "-- Ratings are half stars: 1 = 0.5 stars ... 10 = 5 stars.\n\n"
    )
    return {
        "050_profile_demo_ratings.sql": note
        + "INSERT INTO profile.ratings (user_id, film_id, half_stars, rated_at) VALUES\n"
        + ",\n".join(ratings)
        + "\nON CONFLICT (user_id, film_id) DO NOTHING;\n",
        "060_profile_demo_diary.sql": note
        + "-- One log per rated film in 2026, and a rewatch of some five-star films.\n\n"
        + "INSERT INTO profile.diary_entries\n"
        + "    (id, user_id, film_id, watched_on, half_stars, rewatch, created_at)\n"
        + "VALUES\n"
        + ",\n".join(entries)
        + "\nON CONFLICT (id) DO NOTHING;\n",
        "070_profile_demo_watchlist.sql": note
        + "-- Two films each account has not rated.\n\n"
        + "INSERT INTO profile.watchlist (user_id, film_id, added_at) VALUES\n"
        + ",\n".join(watchlist)
        + "\nON CONFLICT (user_id, film_id) DO NOTHING;\n",
    }


def main():
    outputs = {
        "030_identity_demo_users.sql": users_sql(),
        "040_catalog_demo_films.sql": films_sql(),
        **profile_sql(),
    }
    for name, text in outputs.items():
        (SEED / name).write_bytes(text.encode("utf-8"))
        print(f"wrote db/seed/{name}")


if __name__ == "__main__":
    main()
