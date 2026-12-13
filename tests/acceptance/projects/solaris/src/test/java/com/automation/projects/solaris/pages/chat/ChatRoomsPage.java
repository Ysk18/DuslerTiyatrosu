package com.automation.projects.solaris.pages.chat;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The Rooms page (W-CHAT-07, web): the list of rooms and conversations, and the open room with its timeline
 * and composer (FR-11.9, FR-11.14). The app splits it into the Rooms tab (M-CHAT-01) and the room
 * (M-CHAT-10); only the room's anchor is here so far, the other keys are web only. Rows and messages carry their id in the test id.
 */
public class ChatRoomsPage {

    /**
     * In the app, the open room (M-CHAT-10), as a notification opens it; on the web, the rooms list with the
     * open room (W-CHAT-07). An app scenario on the Rooms tab (M-CHAT-01) needs its own page class, not this
     * anchor.
     */
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-CHAT-10").web(Locator.testId("W-CHAT-07"));

    public static final Locator DISCOVER = Locator.testId("W-CHAT-07.discover");

    public static final Locator JOIN_WITH_CODE = Locator.testId("W-CHAT-07.join-code");

    public static final Locator NEW_ROOM = Locator.testId("W-CHAT-07.new-room");

    public static final Locator ROOMS_TAB = Locator.testId("W-CHAT-07.tab-rooms");

    public static final Locator MESSAGES_TAB = Locator.testId("W-CHAT-07.tab-messages");

    /** Acceptance Lounge in the list (db/seed/091_chat_demo_acceptance.sql). */
    public static final Locator LOUNGE = Locator.testId("W-CHAT-07.room-01900000-0000-7000-8000-00000000d001");

    /** Acceptance Club in the list (db/seed/091_chat_demo_acceptance.sql). */
    public static final Locator CLUB = Locator.testId("W-CHAT-07.room-01900000-0000-7000-8000-00000000d002");

    /** The open room's name above its timeline. */
    public static final Locator ROOM_NAME = Locator.testId("W-CHAT-07.room-name");

    public static final Locator INFO = Locator.testId("W-CHAT-07.info");

    public static final Locator MESSAGES = Locator.testId("W-CHAT-07.messages");

    /** deniz's welcome, the lounge's only message after `yarn db:reset`. */
    public static final Locator WELCOME_MESSAGE =
            Locator.testId("W-CHAT-07.message-01900000-0000-7000-8000-00000000d101");

    /** The lounge's second message: the one the scenario sends (the seed has one). */
    public static final Locator SECOND_MESSAGE =
            Locator.css("[data-testid=\"W-CHAT-07.messages\"] > li[data-testid^=\"W-CHAT-07.message-\"]:nth-of-type(2)");

    public static final Locator COMPOSER = Locator.testId("W-CHAT-07.composer");

    public static final Locator SEND = Locator.testId("W-CHAT-07.send");
}
