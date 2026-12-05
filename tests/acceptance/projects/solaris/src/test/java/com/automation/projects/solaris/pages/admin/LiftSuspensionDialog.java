package com.automation.projects.solaris.pages.admin;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Web only: "Lift the suspension for @name?" on a user's admin page (W-ADMIN-06, #150; FR-04.4). */
public class LiftSuspensionDialog {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ADMIN-06");

    /** Why it is lifted (required). */
    public static final Locator REASON = Locator.testId("W-ADMIN-06.reason");

    public static final Locator CONFIRM = Locator.testId("W-ADMIN-06.confirm");

    public static final Locator ERROR = Locator.testId("W-ADMIN-06.error");

    /** After the dialog closes, on the user's page: the "suspension lifted" toast. */
    public static final Locator LIFTED = Locator.testId("W-ADMIN-06.toast");
}
