package com.automation.projects.solaris.pages.catalog;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Search results (web W-SEARCH-02 at {@code /search?q=}, mobile M-SEARCH-02, the Search tab; FR-05.5, FR-05.6).
 * Results are keyed by TMDB id ({@code .film.<id>}, {@code .person.<id>}). The app has its own search field here;
 * the web types into the top bar's {@link SearchBox} and opens this page with "See all results".
 */
public class SearchPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SEARCH-02").web(Locator.testId("W-SEARCH-02"));

    /** App only: the search field in the app bar. */
    public static final Locator FIELD = Locator.testId("M-SEARCH-02.field");

    public static final Locator FILM_INCEPTION =
            Locator.testId("M-SEARCH-02.film.27205").web(Locator.testId("W-SEARCH-02.film.27205"));

    public static final Locator FILM_INTERSTELLAR =
            Locator.testId("M-SEARCH-02.film.157336").web(Locator.testId("W-SEARCH-02.film.157336"));

    public static final Locator PERSON_NOLAN =
            Locator.testId("M-SEARCH-02.person.525").web(Locator.testId("W-SEARCH-02.person.525"));

    /** "Nothing for “…”": no film and no person matches. */
    public static final Locator NO_RESULTS =
            Locator.testId("M-SEARCH-02.no-results").web(Locator.testId("W-SEARCH-02.no-results"));

    /** Web only: "No films match", when the filters leave no film. */
    public static final Locator NO_FILM_MATCHES = Locator.testId("W-SEARCH-02.no-film-matches");

    /** Web only: "Filters · n" in the toolbar; opens the filters in a dialog at every width. */
    public static final Locator FILTERS = Locator.testId("W-SEARCH-02.filters");

    /** Web only: the ✕ of the filter dialog. */
    public static final Locator FILTERS_CLOSE = Locator.testId("W-SEARCH-02.filter-sheet.close");

    /** Web only: the Drama genre (18) in the filter dialog; Inception is not a drama. */
    public static final Locator GENRE_DRAMA = Locator.testId("W-SEARCH-02.genre.18");

    /** Web only: the Science Fiction genre (878) in the filter dialog; Inception is one. */
    public static final Locator GENRE_SCIENCE_FICTION = Locator.testId("W-SEARCH-02.genre.878");
}
