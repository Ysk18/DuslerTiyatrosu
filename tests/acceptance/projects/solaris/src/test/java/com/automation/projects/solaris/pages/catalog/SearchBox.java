package com.automation.projects.solaris.pages.catalog;

import com.automation.core.pages.Locator;

/**
 * Web only: the search field in the top bar and its dropdown (W-SEARCH-01; FR-05.5), on every page. It has no
 * anchor, so scenarios use it as {@code SearchBox.FIELD} from the page they are on. Suggestions are keyed by
 * TMDB id.
 */
public class SearchBox {

    public static final Locator FIELD = Locator.testId("W-SEARCH-01.field");

    public static final Locator FILM_INCEPTION = Locator.testId("W-SEARCH-01.film.27205");

    public static final Locator PERSON_NOLAN = Locator.testId("W-SEARCH-01.person.525");

    /** "No films or people match." */
    public static final Locator NO_RESULTS = Locator.testId("W-SEARCH-01.no-results");

    /** "See all results": opens W-SEARCH-02 for the typed text. */
    public static final Locator SEE_ALL = Locator.testId("W-SEARCH-01.see-all");
}
