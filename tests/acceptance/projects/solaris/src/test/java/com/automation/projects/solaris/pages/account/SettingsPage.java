package com.automation.projects.solaris.pages.account;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** The settings hub (mobile M-SETTINGS-01). */
public class SettingsPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SETTINGS-01");

    /** Account & security (M-ACCOUNT-01). */
    public static final Locator ACCOUNT = Locator.testId("M-SETTINGS-01.account");

    public static final Locator PRIVACY = Locator.testId("M-SETTINGS-01.privacy");

    public static final Locator BLOCKED_USERS = Locator.testId("M-SETTINGS-01.blocked-users");

    /** Mobile only: the Verified account row, which opens the blue tick screen (M-VERIFIED-01). */
    public static final Locator VERIFIED_ACCOUNT = Locator.testId("M-SETTINGS-01.verified-account");
}
