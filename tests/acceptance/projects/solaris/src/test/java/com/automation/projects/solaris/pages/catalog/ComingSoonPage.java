package com.automation.projects.solaris.pages.catalog;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Coming Soon (web W-SOON-01 at {@code /coming-soon}, mobile M-SOON-01 from the Search tab; FR-06.2–FR-06.5).
 * Films are keyed by TMDB id ({@code .film-<id>}), genres by genre id ({@code .genre-<id>}). The seed
 * (db/seed/025_catalog_upcoming_films.sql, yarn db:reset) lists three made-up films dated from the reset day:
 * The Lantern Keeper (9100001, Horror, Turkish date), Paper Comets (9100002, Animation, worldwide date only)
 * and Harbour of Echoes (9100003, Drama). No upcoming film is a Western, so that genre has
 * no chip.
 */
public class ComingSoonPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SOON-01").web(Locator.testId("W-SOON-01"));

    /** App only: the Coming Soon button in the Search tab's app bar. */
    public static final Locator OPEN_FROM_SEARCH = Locator.testId("M-SEARCH-02.coming-soon");

    public static final Locator FILM_LANTERN_KEEPER =
            Locator.testId("M-SOON-01.film-9100001").web(Locator.testId("W-SOON-01.film-9100001"));

    public static final Locator FILM_PAPER_COMETS =
            Locator.testId("M-SOON-01.film-9100002").web(Locator.testId("W-SOON-01.film-9100002"));

    public static final Locator FILM_HARBOUR_OF_ECHOES =
            Locator.testId("M-SOON-01.film-9100003").web(Locator.testId("W-SOON-01.film-9100003"));

    /** "Worldwide date" on Paper Comets, which has no Turkish date (FR-06.3). */
    public static final Locator PAPER_COMETS_WORLDWIDE = Locator.testId("M-SOON-01.film-9100002.worldwide")
            .web(Locator.testId("W-SOON-01.film-9100002.worldwide"));

    public static final Locator GENRE_ALL = Locator.testId("M-SOON-01.genre-all").web(Locator.testId("W-SOON-01.genre-all"));

    public static final Locator GENRE_HORROR =
            Locator.testId("M-SOON-01.genre-27").web(Locator.testId("W-SOON-01.genre-27"));

    /** Never shown: only genres with an upcoming film have a chip. */
    public static final Locator GENRE_WESTERN =
            Locator.testId("M-SOON-01.genre-37").web(Locator.testId("W-SOON-01.genre-37"));

    /** "Show all genres", in the empty state of a genre with no upcoming film. */
    public static final Locator SHOW_ALL = Locator.testId("M-SOON-01.show-all").web(Locator.testId("W-SOON-01.show-all"));

    /** Web only: the List option of the Wall / List switch. In the list view the bookmarks always show. */
    public static final Locator VIEW_LIST = Locator.testId("W-SOON-01.view.list");

    /** The watchlist bookmark of Harbour of Echoes (FR-06.6). */
    public static final Locator HARBOUR_BOOKMARK = Locator.testId("M-SOON-01.film-9100003.watchlist")
            .web(Locator.testId("W-SOON-01.film-9100003.watchlist"));

    /** Web: "Log in" in the prompt a guest gets when they press a bookmark (W-SYSTEM-05). */
    public static final Locator GUEST_PROMPT_LOG_IN = Locator.testId("W-SYSTEM-05.guest-prompt.log-in");

    /**
     * Web: Harbour of Echoes' bookmark pressed, so the film is on the watchlist, and the change answered
     * (the button has {@code aria-busy} while it is on its way and ignores a tap; it is disabled only
     * until the film's state is known).
     */
    public static final Locator HARBOUR_ON_WATCHLIST =
            Locator.css("[data-testid=\"W-SOON-01.film-9100003.watchlist\"][aria-pressed=\"true\"]"
                    + ":not([disabled]):not([aria-busy=\"true\"])");

    /** Web: Harbour of Echoes' bookmark not pressed, and the change answered (not {@code aria-busy}). */
    public static final Locator HARBOUR_NOT_ON_WATCHLIST =
            Locator.css("[data-testid=\"W-SOON-01.film-9100003.watchlist\"][aria-pressed=\"false\"]"
                    + ":not([disabled]):not([aria-busy=\"true\"])");

    /** "This product uses the TMDB API but is not endorsed or certified by TMDB." (NFR-28). */
    public static final Locator ATTRIBUTION =
            Locator.testId("M-SOON-01.attribution").web(Locator.testId("W-SOON-01.attribution"));
}
