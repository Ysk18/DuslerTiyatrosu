package com.automation.projects.solaris.pages.admin;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Web only: "Revoke the blue tick for @name?" on a user's admin page (W-ADMIN-07; FR-03.5). */
public class RevokeDialog {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ADMIN-07");

    /** The reason the user sees on their status card (required). */
    public static final Locator REASON = Locator.testId("W-ADMIN-07.reason");

    public static final Locator CONFIRM = Locator.testId("W-ADMIN-07.confirm");

    public static final Locator ERROR = Locator.testId("W-ADMIN-07.error");

    /** After the dialog closes, on the user's page: the "blue tick removed" toast. */
    public static final Locator REVOKED = Locator.testId("W-ADMIN-07.toast");
}
