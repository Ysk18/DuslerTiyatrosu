package com.automation.projects.solaris.pages.admin;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Admin statistics (web W-ADMIN-01), the admin home at /admin. Web only (FR-04.8). */
public class AdminStatisticsPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ADMIN-01");

    public static final Locator RELOAD = Locator.testId("W-ADMIN-01.reload");
    public static final Locator USERS_COUNT = Locator.testId("W-ADMIN-01.count-users");
    public static final Locator REPORTS_COUNT = Locator.testId("W-ADMIN-01.count-reports");
}
