package com.automation.projects.solaris.pages.settings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Settings → Blocked users (web W-SAFETY-01, mobile M-SAFETY-03). The same class as authz-web (#146) with the
 * app's locators added. The app keys each row by user id (`M-SAFETY-03.row.<id>`, `….unblock`), so its rows have
 * no fixed locator here.
 */
public class BlockedUsersPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SAFETY-03").web(Locator.testId("W-SAFETY-01"));

    /** Web only. */
    public static final Locator BLOCKED_USER = Locator.testId("W-SAFETY-01.blocked-user");

    /** Web only. */
    public static final Locator UNBLOCK = Locator.testId("W-SAFETY-01.unblock");

    public static final Locator CONFIRM_UNBLOCK =
            Locator.testId("M-SAFETY-03.unblock-confirm").web(Locator.testId("W-SAFETY-01.confirm-unblock"));

    /** "You haven't blocked anyone." */
    public static final Locator EMPTY = Locator.testId("M-SAFETY-03.empty").web(Locator.testId("W-SAFETY-01.empty"));

    /** Web only: the app loads the next page when the list's end is reached. */
    public static final Locator LOAD_MORE = Locator.testId("W-SAFETY-01.load-more");
}
