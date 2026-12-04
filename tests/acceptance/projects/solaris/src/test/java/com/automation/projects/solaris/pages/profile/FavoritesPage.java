package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Favorites picker (FR-07.2): at most four favorite films, in order. App: M-PROFILE-05
 * ({@code favorites_screen.dart}) with a film search sheet ({@code M-PROFILE-05.add-sheet}, {@code owner_sheets.dart}).
 * Web: the "Favorite films" dialog ({@code FavoritesDialog} in {@code ListDialogs.tsx}, design W-PROFILE-03) with
 * the search inline. Rows are keyed by film id, so the seeded films Inception (27205) and Interstellar (157336,
 * {@code db/seed/020_catalog_films.sql}) have their own constants.
 */
public class FavoritesPage {

    // TODO(locator): the web dialog has no test id; suggested W-PROFILE-03 on its content.
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PROFILE-05").web(Locator.testId(""));

    // TODO(locator): the web dialog's Save button has no test id; suggested W-PROFILE-03.save.
    public static final Locator SAVE = Locator.testId("M-PROFILE-05.save").web(Locator.testId(""));

    /** Mobile only: opens the film search sheet. On the web the search field is always in the dialog. */
    public static final Locator ADD = Locator.testId("M-PROFILE-05.add");

    /** The film search field ("Add a favorite"). */
    public static final Locator SEARCH_FIELD = Locator.testId("M-PROFILE-05.add-sheet.query")
            .web(Locator.css("[role=\"dialog\"] input[type=\"search\"]"));

    /** Mobile only: the search button of the sheet; the web searches while typing. */
    public static final Locator SEARCH = Locator.testId("M-PROFILE-05.add-sheet.search");

    // TODO(locator): web search results (FilmSearch.tsx) are buttons without test ids; suggested
    // W-PROFILE-03.result-<filmId>, like the app.
    public static final Locator RESULT_INCEPTION =
            Locator.testId("M-PROFILE-05.add-sheet.result-27205").web(Locator.testId(""));

    public static final Locator RESULT_INTERSTELLAR =
            Locator.testId("M-PROFILE-05.add-sheet.result-157336").web(Locator.testId(""));

    /** Mobile: the chosen film's row. Web: its "Remove favorite" button, which is there only for a chosen film. */
    public static final Locator INCEPTION = Locator.testId("M-PROFILE-05.favorite-27205")
            .web(Locator.css("[aria-label=\"Remove favorite: Inception\"]"));

    public static final Locator INTERSTELLAR = Locator.testId("M-PROFILE-05.favorite-157336")
            .web(Locator.css("[aria-label=\"Remove favorite: Interstellar\"]"));

    public static final Locator INTERSTELLAR_UP = Locator.testId("M-PROFILE-05.favorite-157336.up")
            .web(Locator.css("[aria-label=\"Move up: Interstellar\"]"));

    public static final Locator INCEPTION_REMOVE = Locator.testId("M-PROFILE-05.favorite-27205.remove")
            .web(Locator.css("[aria-label=\"Remove favorite: Inception\"]"));

    public static final Locator INTERSTELLAR_REMOVE = Locator.testId("M-PROFILE-05.favorite-157336.remove")
            .web(Locator.css("[aria-label=\"Remove favorite: Interstellar\"]"));
}
