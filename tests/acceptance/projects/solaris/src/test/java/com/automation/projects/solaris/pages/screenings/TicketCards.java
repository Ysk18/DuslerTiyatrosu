package com.automation.projects.solaris.pages.screenings;

import com.automation.core.pages.Locator;

/**
 * The ticket cards on Home (C-TICKET-CARD, FR-14.4): a Film Event the user has a ticket for. No
 * anchor: scenarios use it as {@code "TicketCards.TICKET_CARD"} on HomePage. In the app each card's
 * id ends with the event id.
 */
public class TicketCards {
    public static final Locator TICKET_CARD = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"C-TICKET-CARD.+\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'C-TICKET-CARD.'"))
            .web(Locator.testId("C-TICKET-CARD"));
}
