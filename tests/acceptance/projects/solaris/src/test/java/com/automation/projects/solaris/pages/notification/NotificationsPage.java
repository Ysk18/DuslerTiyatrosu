package com.automation.projects.solaris.pages.notification;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The notifications page (web W-NOTIF-02 at /notifications, mobile M-NOTIF-01; FR-12.4). Web rows
 * carry their kind (`W-NOTIF-02.row.<kind>`), so a key finds the newest row of that kind. The app's
 * rows are keyed by notification id, so an app row key names one seeded notice.
 *
 * <p>The web row ids are not unique: every row of a kind has the same one. The actions take the
 * first visible match, which is the newest row (the list is newest first). Never write a step that
 * needs one of these ids to match a single row.
 */
public class NotificationsPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-NOTIF-01").web(Locator.testId("W-NOTIF-02"));

    /** A decision on the user's blue tick application (FR-03.2); opens the verified account page. */
    public static final Locator VERIFICATION_APPROVED = Locator.testId("W-NOTIF-02.row.verification-approved");
    public static final Locator VERIFICATION_REJECTED = Locator.testId("W-NOTIF-02.row.verification-rejected");
    public static final Locator VERIFICATION_REVOKED = Locator.testId("W-NOTIF-02.row.verification-revoked");

    /**
     * "You're now a room moderator in a room" (FR-12.1); opens the room. In the app the row is keyed by
     * id: baran's seeded notice for Acceptance Club (db/seed/096_notification_demo_acceptance.sql).
     */
    public static final Locator ROOM_MODERATOR = Locator.testId("M-NOTIF-01.row.01900000-0000-7000-8000-00000000e003")
            .web(Locator.testId("W-NOTIF-02.row.room-moderator"));
    /** A removed review (FR-15.6); opens nothing. In the app, baran's seeded notice. */
    public static final Locator CONTENT_REMOVED = Locator.testId("M-NOTIF-01.row.01900000-0000-7000-8000-00000000e004")
            .web(Locator.testId("W-NOTIF-02.row.content-removed"));

    /** "Mark all as read"; shown only while something is unread. */
    public static final Locator MARK_ALL_READ =
            Locator.testId("M-NOTIF-01.mark-all-read").web(Locator.testId("W-NOTIF-02.mark-all-read"));
    /** Web only: "N unread" next to the tabs. */
    public static final Locator UNREAD_COUNT = Locator.testId("W-NOTIF-02.unread");
    /** Web only: the All and Unread tabs. */
    public static final Locator ALL_TAB = Locator.testId("W-NOTIF-02.tab.all");
    public static final Locator UNREAD_TAB = Locator.testId("W-NOTIF-02.tab.unread");
    /** "You're all caught up": nothing to show (on the web also the Unread tab with nothing unread). */
    public static final Locator ALL_CAUGHT_UP =
            Locator.testId("M-NOTIF-01.all-caught-up").web(Locator.testId("W-NOTIF-02.all-caught-up"));
}
