package com.automation.projects.solaris.pages.admin;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** The admin user list (web W-ADMIN-02) at /admin/users. Web only (FR-04.8). */
public class AdminUsersPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ADMIN-02");

    public static final Locator SEARCH = Locator.testId("W-ADMIN-02.search");
    public static final Locator STATUS_FILTER = Locator.testId("W-ADMIN-02.status");
    /** The seeded user ada's row (db/seed). */
    public static final Locator ROW_ADA = Locator.testId("W-ADMIN-02.row-ada");
}
