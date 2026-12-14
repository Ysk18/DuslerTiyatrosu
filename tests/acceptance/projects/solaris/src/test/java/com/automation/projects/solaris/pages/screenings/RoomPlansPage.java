package com.automation.projects.solaris.pages.screenings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * A room's Movie Nights and Film Events (W-NIGHT-02, web only; the app shows them in the room,
 * #154). Cards carry the night's or event's id in the test id, so the card keys match the first.
 */
public class RoomPlansPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-NIGHT-02");

    public static final Locator NEW_MOVIE_NIGHT = Locator.testId("W-NIGHT-02.new-movie-night");
    public static final Locator NEW_FILM_EVENT = Locator.testId("W-NIGHT-02.new-film-event");
    /** The first Movie Night card (W-NIGHT-01). */
    public static final Locator FIRST_NIGHT = Locator.css("[data-testid^=\"W-NIGHT-01.card-\"]");
    /** The first Film Event card (W-EVENT-03). */
    public static final Locator FIRST_EVENT = Locator.css("[data-testid^=\"W-EVENT-03.card-\"]");
}
