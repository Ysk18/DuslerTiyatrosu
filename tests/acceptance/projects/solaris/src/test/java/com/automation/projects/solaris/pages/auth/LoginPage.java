package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Log in (web W-AUTH-02). Web only for now: the app's Log in (M-AUTH-04) adds its ids here with
 * {@code Locator.testId("M-AUTH-04…").web(...)} when its scenarios are written.
 */
public class LoginPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-AUTH-02");

    public static final Locator EMAIL = Locator.testId("W-AUTH-02.email");
    public static final Locator PASSWORD = Locator.testId("W-AUTH-02.password");
    public static final Locator LOG_IN = Locator.testId("W-AUTH-02.log-in");
    /** "E-mail or password is incorrect." under the password. */
    public static final Locator PASSWORD_ERROR = Locator.testId("W-AUTH-02.password-error");
    /** Session ended, not verified, too many attempts, no connection. */
    public static final Locator BANNER = Locator.testId("W-AUTH-02.banner");
    public static final Locator FORGOT_PASSWORD = Locator.testId("W-AUTH-02.forgot-password");
    public static final Locator CREATE_ACCOUNT = Locator.testId("W-AUTH-02.create-account");
}
