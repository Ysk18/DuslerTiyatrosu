package com.automation.projects.solaris.pages.admin;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Web only: "Suspend @name?" on a user's admin page (W-ADMIN-05, #150; FR-04.4). */
public class SuspendDialog {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ADMIN-05");

    /** The reason the user will see (required). */
    public static final Locator REASON = Locator.testId("W-ADMIN-05.reason");

    /** The duration labels (their radios are screen-reader only, so the label carries the id). */
    public static final Locator SEVEN_DAYS = Locator.testId("W-ADMIN-05.duration-7-days");
    public static final Locator UNTIL_LIFTED = Locator.testId("W-ADMIN-05.duration-until-lifted");

    public static final Locator CONFIRM = Locator.testId("W-ADMIN-05.confirm");

    public static final Locator ERROR = Locator.testId("W-ADMIN-05.error");

    /** After the dialog closes, on the user's page: the "suspended" toast. */
    public static final Locator SUSPENDED = Locator.testId("W-ADMIN-05.toast");
}
