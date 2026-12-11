package com.automation.projects.solaris.pages.notification;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The notifications page (web W-NOTIF-02 at /notifications, mobile M-NOTIF-01; FR-12.4). Web rows
 * carry their kind (`W-NOTIF-02.row.<kind>`), so a key finds the newest row of that kind. The app's
 * rows are keyed by notification id, so the row keys are web only.
 *
 * <p>The row ids are not unique: every row of a kind has the same one. The actions take the first
 * visible match, which is the newest row (the list is newest first). Never write a step that needs
 * one of these ids to match a single row.
 */
public class NotificationsPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-NOTIF-01").web(Locator.testId("W-NOTIF-02"));

    /** A decision on the user's blue tick application (FR-03.2); opens the verified account page. */
    public static final Locator VERIFICATION_APPROVED = Locator.testId("W-NOTIF-02.row.verification-approved");
    public static final Locator VERIFICATION_REJECTED = Locator.testId("W-NOTIF-02.row.verification-rejected");
    public static final Locator VERIFICATION_REVOKED = Locator.testId("W-NOTIF-02.row.verification-revoked");
}
