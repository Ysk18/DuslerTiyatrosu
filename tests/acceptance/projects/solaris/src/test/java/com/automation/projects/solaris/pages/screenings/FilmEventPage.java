package com.automation.projects.solaris.pages.screenings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * A Film Event (M-EVENT-02, W-EVENT-02, FR-14.2–FR-14.4): Going, the ticket mark, Not going, the
 * ticket and festival links, and the creator's change and cancel.
 */
public class FilmEventPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-EVENT-02").web(Locator.testId("W-EVENT-02"));

    public static final Locator GOING = Locator.testId("M-EVENT-02.going").web(Locator.testId("W-EVENT-02.going"));
    /** "I have a ticket" (FR-14.3); shown once the user is going. */
    public static final Locator TICKET = Locator.testId("M-EVENT-02.ticket").web(Locator.testId("W-EVENT-02.ticket"));
    public static final Locator NOT_GOING =
            Locator.testId("M-EVENT-02.not-going").web(Locator.testId("W-EVENT-02.not-going"));
    public static final Locator TICKET_LINK =
            Locator.testId("M-EVENT-02.ticket-link").web(Locator.testId("W-EVENT-02.ticket-link"));
    public static final Locator CANCEL = Locator.testId("M-EVENT-02.cancel").web(Locator.testId("W-EVENT-02.cancel"));
}
