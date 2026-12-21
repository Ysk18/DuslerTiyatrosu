package com.automation.projects.solaris.pages.screenings;

import com.automation.core.pages.Locator;

/**
 * The ticket cards on Home (C-TICKET-CARD, FR-14.4): a Film Event the user has a ticket for. No
 * anchor: scenarios use it as {@code "TicketCards.TICKET_CARD"} on HomePage. Each card's id ends with
 * the event id: {@code M-HOME-01.ticket.<id>} in the app, {@code W-HOME-01.ticket.<id>} on the web.
 */
public class TicketCards {
    public static final Locator TICKET_CARD = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-HOME-01\\\\.ticket\\\\..+\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-HOME-01.ticket.'"))
            .web(Locator.css("[data-testid^='W-HOME-01.ticket.']"));
}
