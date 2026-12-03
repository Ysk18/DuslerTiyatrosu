package com.automation.projects.solaris.pages.account;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** The settings hub (mobile M-SETTINGS-01). */
public class SettingsPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SETTINGS-01");

    public static final Locator PRIVACY = Locator.testId("M-SETTINGS-01.privacy");

    public static final Locator BLOCKED_USERS = Locator.testId("M-SETTINGS-01.blocked-users");
}
