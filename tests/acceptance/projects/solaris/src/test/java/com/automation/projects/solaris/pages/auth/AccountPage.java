package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Settings → Account (web W-ACCOUNT-01). Web only for now; the app's screen is M-ACCOUNT-01. */
public class AccountPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ACCOUNT-01");

    public static final Locator EMAIL = Locator.testId("W-ACCOUNT-01.email");
    public static final Locator USERNAME = Locator.testId("W-ACCOUNT-01.username");
    public static final Locator CHANGE_PASSWORD = Locator.testId("W-ACCOUNT-01.change-password");
    public static final Locator LOG_OUT = Locator.testId("W-ACCOUNT-01.log-out");
    public static final Locator LOG_OUT_EVERYWHERE = Locator.testId("W-ACCOUNT-01.log-out-everywhere");
    public static final Locator DELETE_ACCOUNT = Locator.testId("W-ACCOUNT-01.delete-account");

    /** CONNECTED ACCOUNTS: the Google row ("Connected · address" or "Not connected"). */
    public static final Locator GOOGLE = Locator.testId("W-ACCOUNT-01.google");

    /** Google's "Continue with Google" button in the row of an account without Google: connects in one step, no password (ADR 0027). */
    public static final Locator CONNECT_GOOGLE = Locator.testId("W-ACCOUNT-01.connect-google");
}
