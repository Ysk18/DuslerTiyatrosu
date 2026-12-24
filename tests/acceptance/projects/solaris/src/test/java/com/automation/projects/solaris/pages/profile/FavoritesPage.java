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

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PROFILE-05").web(Locator.testId("W-PROFILE-03"));

    public static final Locator SAVE = Locator.testId("M-PROFILE-05.save").web(Locator.testId("W-PROFILE-03.save"));

    /** Mobile only: opens the film search sheet. On the web the search field is always in the dialog. */
    public static final Locator ADD = Locator.testId("M-PROFILE-05.add");

    /** The film search field ("Add a favorite"). */
    public static final Locator SEARCH_FIELD =
            Locator.testId("M-PROFILE-05.add-sheet.query").web(Locator.testId("W-PROFILE-03.search"));

    /** Mobile only: the search button of the sheet; the web searches while typing. */
    public static final Locator SEARCH = Locator.testId("M-PROFILE-05.add-sheet.search");

    public static final Locator RESULT_INCEPTION = Locator.testId("M-PROFILE-05.add-sheet.result-27205")
            .web(Locator.testId("W-PROFILE-03.result-27205"));

    public static final Locator RESULT_INTERSTELLAR = Locator.testId("M-PROFILE-05.add-sheet.result-157336")
            .web(Locator.testId("W-PROFILE-03.result-157336"));

    /** Mobile: the chosen film's row. Web: its "Remove favorite" button, which is there only for a chosen film. */
    public static final Locator INCEPTION = Locator.testId("M-PROFILE-05.favorite-27205")
            .web(Locator.css("[aria-label=\"Remove favorite: Inception\"]"));

    public static final Locator INTERSTELLAR = Locator.testId("M-PROFILE-05.favorite-157336")
            .web(Locator.css("[aria-label=\"Remove favorite: Interstellar\"]"));

    /**
     * Mobile only: ⋯ under the film ("Options for Inception"), which holds Move left, Move right,
     * Replace and Remove; the web shows its buttons on the film.
     */
    public static final Locator INCEPTION_MORE = Locator.testId("M-PROFILE-05.favorite-27205.more");

    public static final Locator INTERSTELLAR_MORE = Locator.testId("M-PROFILE-05.favorite-157336.more");

    /** "Move left"; in the app inside {@link #INTERSTELLAR_MORE}. */
    public static final Locator INTERSTELLAR_UP = Locator.testId("M-PROFILE-05.favorite-157336.up")
            .web(Locator.css("[aria-label=\"Move left: Interstellar\"]"));

    /** In the app inside {@link #INCEPTION_MORE}. */
    public static final Locator INCEPTION_REMOVE = Locator.testId("M-PROFILE-05.favorite-27205.remove")
            .web(Locator.css("[aria-label=\"Remove favorite: Inception\"]"));

    /** In the app inside {@link #INTERSTELLAR_MORE}. */
    public static final Locator INTERSTELLAR_REMOVE = Locator.testId("M-PROFILE-05.favorite-157336.remove")
            .web(Locator.css("[aria-label=\"Remove favorite: Interstellar\"]"));
}
