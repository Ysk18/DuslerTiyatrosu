package com.automation.projects.solaris.pages.notification;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The bell's dropdown in the web header (W-NOTIF-01, web only; FR-12.9): the latest five, "Mark all as
 * read" and "See all". Rows carry their kind (`W-NOTIF-01.row.<kind>`), as on the notifications page.
 */
public class NotificationDropdown {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-NOTIF-01.panel");

    /** "You're now a room moderator in a room" (FR-12.1); opens the room. */
    public static final Locator ROOM_MODERATOR = Locator.testId("W-NOTIF-01.row.room-moderator");
    /** A removed review (FR-15.6); opens nothing. */
    public static final Locator CONTENT_REMOVED = Locator.testId("W-NOTIF-01.row.content-removed");

    public static final Locator MARK_ALL_READ = Locator.testId("W-NOTIF-01.mark-all-read");
    /** Opens the notifications page (W-NOTIF-02). */
    public static final Locator SEE_ALL = Locator.testId("W-NOTIF-01.see-all");
}
