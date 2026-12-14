package com.automation.projects.solaris.pages.shell;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The film page (W-FILM-01, catalog's FilmPage.tsx at {@code /film/:id}), only as far as the shell
 * scenarios need it: that the right page loaded. The catalog owner's page class covers its content.
 */
public class ShellFilmPage {

    /** The facts row (year, runtime, genres) that every film page shows, with or without TMDB details. */
    // TODO(locator): FilmPage.tsx has no test ids; ask for data-testid="W-FILM-01" on its <article>.
    @PageAnchor
    public static final Locator SCREEN = Locator.css("main#content ul[aria-label='Film facts']");
}
