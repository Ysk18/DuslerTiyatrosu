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

    /** Mobile: Create on the Rooms tab; web: New room (FR-11.1). */
    public static final Locator NEW_ROOM = Locator.testId("M-CHAT-01.create").web(Locator.testId("W-CHAT-07.new-room"));

    /** Mobile: Join code on the Rooms tab; web: Join with code (FR-11.3). */
    public static final Locator JOIN_WITH_CODE =
            Locator.testId("M-CHAT-01.join-code").web(Locator.testId("W-CHAT-07.join-code"));

    /** Acceptance Club (db/seed/091_chat_demo_acceptance.sql), the room the invite code joins. */
    public static final Locator CLUB = Locator.testId("M-CHAT-01.room.01900000-0000-7000-8000-00000000d002")
            .web(Locator.testId("W-CHAT-07.room-01900000-0000-7000-8000-00000000d002"));

    /** Acceptance Unread Room (db/seed/093_chat_demo_acceptance_rooms.sql). */
    public static final Locator UNREAD_ROOM = Locator.testId("M-CHAT-01.room.01900000-0000-7000-8000-00000000d005")
            .web(Locator.testId("W-CHAT-07.room-01900000-0000-7000-8000-00000000d005"));

    /** The unread counter of Acceptance Unread Room, there until the room is opened (FR-11.14). */
    public static final Locator UNREAD_COUNT = Locator.testId("M-CHAT-01.room.01900000-0000-7000-8000-00000000d005.unread")
            .web(Locator.testId("W-CHAT-07.room-01900000-0000-7000-8000-00000000d005.unread"));

    /** Acceptance Screening Room (db/seed/092_chat_demo_acceptance_messages.sql). */
    public static final Locator SCREENING_ROOM = Locator.testId("M-CHAT-01.room.01900000-0000-7000-8000-00000000d003")
            .web(Locator.testId("W-CHAT-07.room-01900000-0000-7000-8000-00000000d003"));

    /** Acceptance Spoiler Room (db/seed/092_chat_demo_acceptance_messages.sql). */
    public static final Locator SPOILER_ROOM = Locator.testId("M-CHAT-01.room.01900000-0000-7000-8000-00000000d004")
            .web(Locator.testId("W-CHAT-07.room-01900000-0000-7000-8000-00000000d004"));
}
