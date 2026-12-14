package com.automation.projects.solaris.pages.chat;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Discover public rooms (W-CHAT-02, web; FR-11.2). The app's Discover (M-CHAT-02) is laid out differently and
 * gets its own keys with the app scenarios. Room cards carry the room's id in their test id.
 */
public class DiscoverRoomsPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-CHAT-02");

    public static final Locator SEARCH = Locator.testId("W-CHAT-02.search");

    public static final Locator SEARCH_SUBMIT = Locator.testId("W-CHAT-02.search-submit");

    /** "View" on Acceptance Lounge, the public room of db/seed/091_chat_demo_acceptance.sql. */
    public static final Locator VIEW_LOUNGE = Locator.testId("W-CHAT-02.view-01900000-0000-7000-8000-00000000d001");
}
