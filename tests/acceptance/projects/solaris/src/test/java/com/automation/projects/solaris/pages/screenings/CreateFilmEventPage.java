package com.automation.projects.solaris.pages.screenings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * New Film Event (M-EVENT-01, W-EVENT-01, FR-14.1): the film, the time, the venue and optional
 * festival and ticket links. In the app the film is chosen in a sheet (Choose a film), and the
 * time is a picker with a valid default.
 */
public class CreateFilmEventPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-EVENT-01").web(Locator.testId("W-EVENT-01"));

    /** App only: opens the film sheet. */
    public static final Locator CHOOSE_FILM = Locator.testId("M-EVENT-01.film");
    public static final Locator FILM_QUERY =
            Locator.testId("M-EVENT-01.film-sheet.query").web(Locator.testId("W-EVENT-01.film.query"));
    public static final Locator FILM_SEARCH =
            Locator.testId("M-EVENT-01.film-sheet.search").web(Locator.testId("W-EVENT-01.film.search"));
    /** The first film found. */
    public static final Locator FIRST_FILM = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-EVENT-01.film-sheet.result-.+\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-EVENT-01.film-sheet.result-'"))
            .web(Locator.css("[data-testid^=\"W-EVENT-01.film.result-\"]"));

    public static final Locator STARTS = Locator.testId("M-EVENT-01.starts").web(Locator.testId("W-EVENT-01.starts"));
    public static final Locator VENUE_NAME =
            Locator.testId("M-EVENT-01.venue-name").web(Locator.testId("W-EVENT-01.venue-name"));
    public static final Locator VENUE_ADDRESS =
            Locator.testId("M-EVENT-01.venue-address").web(Locator.testId("W-EVENT-01.venue-address"));
    public static final Locator TICKET_URL =
            Locator.testId("M-EVENT-01.ticket-url").web(Locator.testId("W-EVENT-01.ticket-url"));
    public static final Locator CREATE = Locator.testId("M-EVENT-01.create").web(Locator.testId("W-EVENT-01.create"));
}
