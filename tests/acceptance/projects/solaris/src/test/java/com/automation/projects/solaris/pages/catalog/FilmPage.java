package com.automation.projects.solaris.pages.catalog;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The film page (web W-FILM-01 at {@code /film/:id}, mobile M-FILM-01; FR-05.3, FR-05.7). The seeded
 * catalogue (db/seed/020_catalog_films.sql, yarn db:reset) has Inception (27205), directed by Christopher
 * Nolan (525), with Leonardo DiCaprio (6193) in the cast. People are keyed by their TMDB id
 * ({@code .director.<id>}, {@code .cast.<id>}), so the constants below name the seeded ones.
 */
public class FilmPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-FILM-01").web(Locator.testId("W-FILM-01"));

    public static final Locator TITLE = Locator.testId("M-FILM-01.title").web(Locator.testId("W-FILM-01.title"));

    /** Year, runtime and genres. */
    public static final Locator FACTS = Locator.testId("M-FILM-01.facts").web(Locator.testId("W-FILM-01.facts"));

    public static final Locator OVERVIEW =
            Locator.testId("M-FILM-01.overview").web(Locator.testId("W-FILM-01.overview"));

    /** Christopher Nolan, director of Inception and Interstellar. */
    public static final Locator DIRECTOR_NOLAN =
            Locator.testId("M-FILM-01.director.525").web(Locator.testId("W-FILM-01.director.525"));

    /** Leonardo DiCaprio, in Inception's cast. */
    public static final Locator CAST_DICAPRIO =
            Locator.testId("M-FILM-01.cast.6193").web(Locator.testId("W-FILM-01.cast.6193"));

    /** "Where to watch": hidden when the film has no platform in the country (FR-05.11). */
    public static final Locator WHERE_TO_WATCH =
            Locator.testId("M-FILM-01.where-to-watch").web(Locator.testId("W-FILM-01.where-to-watch"));

    /**
     * "People who liked this also liked" (FR-10.2): hidden while loading, when empty or when the call
     * fails. Its tiles are keyed by film id ({@code .also-liked.<id>}). In the seed, people who rated
     * Inception highly also rated Interstellar highly, and the other way round.
     */
    public static final Locator ALSO_LIKED =
            Locator.testId("M-FILM-01.also-liked").web(Locator.testId("W-FILM-01.also-liked"));

    /** Interstellar (157336) on Inception's "also liked". */
    public static final Locator ALSO_LIKED_INTERSTELLAR =
            Locator.testId("M-FILM-01.also-liked.157336").web(Locator.testId("W-FILM-01.also-liked.157336"));

    /** Inception (27205) on Interstellar's "also liked". */
    public static final Locator ALSO_LIKED_INCEPTION =
            Locator.testId("M-FILM-01.also-liked.27205").web(Locator.testId("W-FILM-01.also-liked.27205"));

    /** "This product uses the TMDB API but is not endorsed or certified by TMDB." (NFR-28). */
    public static final Locator ATTRIBUTION =
            Locator.testId("M-FILM-01.attribution").web(Locator.testId("W-FILM-01.attribution"));
}
