package com.automation.projects.solaris.pages.settings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Settings → Blocked users (web W-SAFETY-01). Web only for now; the app's screen is M-SAFETY-03. */
public class BlockedUsersPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-SAFETY-01");

    public static final Locator BLOCKED_USER = Locator.testId("W-SAFETY-01.blocked-user");
    public static final Locator UNBLOCK = Locator.testId("W-SAFETY-01.unblock");
    public static final Locator CONFIRM_UNBLOCK = Locator.testId("W-SAFETY-01.confirm-unblock");
    public static final Locator EMPTY = Locator.testId("W-SAFETY-01.empty");
    public static final Locator LOAD_MORE = Locator.testId("W-SAFETY-01.load-more");
}
