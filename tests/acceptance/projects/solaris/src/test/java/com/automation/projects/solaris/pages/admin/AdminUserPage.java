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
}
