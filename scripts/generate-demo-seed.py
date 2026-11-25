#!/usr/bin/env python3
"""Writes the demo seed files in db/seed/ (WBS-17.4, R-05).

The output is deterministic: run it again after changing the lists below and commit the
regenerated .sql files. Never edit those files by hand.

    python3 scripts/generate-demo-seed.py

Taste clusters: every demo user belongs to one cluster and mostly rates its films, so matching
(film twins) and recommendations have something real to find in the demo.
"""

from pathlib import Path

SEED = Path(__file__).resolve().parent.parent / "db" / "seed"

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

# Accounts of db/seed/010_identity_users.sql (fixed ids) and their cluster.
SEEDED_USERS = {
    "01900000-0000-7000-8000-000000000003": "scifi",  # ada
    "01900000-0000-7000-8000-000000000004": "scifi",  # baran
    "01900000-0000-7000-8000-000000000005": "drama",  # cem
    "01900000-0000-7000-8000-000000000006": "horror",  # deniz
    "01900000-0000-7000-8000-000000000007": "horror",  # ece
    "01900000-0000-7000-8000-000000000008": "animation",  # firat
}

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
    for c, films in enumerate(clusters):
        for i, (fid, title, original, released, genres) in enumerate(films):
            genre_list = "{" + ",".join(str(g) for g in genres) + "}"
            popularity, average, votes = demo_popularity(i * len(clusters) + c)
            rows.append(
                f"    ({fid}, {sql_text(title)}, {sql_text(original)}, '{released}', '{genre_list}',"
                f" {popularity}, {average}, {votes})"
            )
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


def main():
    outputs = {
        "030_identity_demo_users.sql": users_sql(),
        "040_catalog_demo_films.sql": films_sql(),
    }
    for name, text in outputs.items():
        (SEED / name).write_bytes(text.encode("utf-8"))
        print(f"wrote db/seed/{name}")


if __name__ == "__main__":
    main()
