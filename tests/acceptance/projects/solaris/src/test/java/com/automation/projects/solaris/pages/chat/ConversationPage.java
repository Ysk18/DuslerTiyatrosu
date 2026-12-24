package com.automation.projects.solaris.pages.chat;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * An open private conversation between two matches (FR-11.12, FR-11.16): M-CHAT-09 in the app, the right
 * pane of the Rooms page (W-CHAT-07) on the web, as "Message" on the relation button opens it.
 */
public class ConversationPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-CHAT-09").web(Locator.testId("W-CHAT-07"));

    /** Web only: the other user's name above the timeline. */
    public static final Locator NAME = Locator.testId("W-CHAT-07.room-name");

    public static final Locator COMPOSER =
            Locator.testId("M-CHAT-09.composer.field").web(Locator.testId("W-CHAT-07.composer"));

    public static final Locator SEND = Locator.testId("M-CHAT-09.composer.send").web(Locator.testId("W-CHAT-07.send"));

    /** The first message: the seeded matches have none, so it is the one the scenario sends. */
    public static final Locator FIRST_MESSAGE = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-CHAT-09\\.message\\.[^.]+\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-CHAT-09.message.'"))
            .web(Locator.css(
                    "[data-testid=\"W-CHAT-07.messages\"] > li[data-testid^=\"W-CHAT-07.message-\"]:nth-of-type(1)"));
}
