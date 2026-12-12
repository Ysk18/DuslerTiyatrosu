package com.automation.projects.solaris.pages.chat;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The Rooms tab of the app (M-CHAT-01): the user's rooms and private conversations. On the web the list
 * is the left pane of the Rooms page (W-CHAT-07), so the same keys work there. Rows carry their room id.
 */
public class RoomListPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-CHAT-01").web(Locator.testId("W-CHAT-07"));

    /** Acceptance Screening Room (db/seed/092_chat_demo_acceptance_messages.sql). */
    public static final Locator SCREENING_ROOM = Locator.testId("M-CHAT-01.room.01900000-0000-7000-8000-00000000d003")
            .web(Locator.testId("W-CHAT-07.room-01900000-0000-7000-8000-00000000d003"));

    /** Acceptance Spoiler Room (db/seed/092_chat_demo_acceptance_messages.sql). */
    public static final Locator SPOILER_ROOM = Locator.testId("M-CHAT-01.room.01900000-0000-7000-8000-00000000d004")
            .web(Locator.testId("W-CHAT-07.room-01900000-0000-7000-8000-00000000d004"));
}
