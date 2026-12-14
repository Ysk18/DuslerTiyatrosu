package com.automation.projects.solaris.pages.admin;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** One user in the admin panel (web W-ADMIN-03) at /admin/users/{id}. Web only (FR-04.8). */
public class AdminUserPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ADMIN-03");

    public static final Locator CHANGE_ROLE = Locator.testId("W-ADMIN-03.change-role");
    public static final Locator SUSPEND = Locator.testId("W-ADMIN-03.suspend");
    public static final Locator LIFT_SUSPENSION = Locator.testId("W-ADMIN-03.lift-suspension");
    /** Only on a verified user's page (FR-03.5). */
    public static final Locator REVOKE_BLUE_TICK = Locator.testId("W-ADMIN-03.revoke-blue-tick");

    /** The history section (FR-04.5), newest first. */
    public static final Locator HISTORY = Locator.testId("W-ADMIN-03.history");

    /** History entries by kind; there may be several of one kind. */
    public static final Locator HISTORY_ROLE_CHANGED = Locator.testId("W-ADMIN-03.history.role-changed");
    public static final Locator HISTORY_SUSPENDED = Locator.testId("W-ADMIN-03.history.suspended");
    public static final Locator HISTORY_LIFTED = Locator.testId("W-ADMIN-03.history.suspension-lifted");
    public static final Locator HISTORY_REVOKED = Locator.testId("W-ADMIN-03.history.verification-revoked");
}
