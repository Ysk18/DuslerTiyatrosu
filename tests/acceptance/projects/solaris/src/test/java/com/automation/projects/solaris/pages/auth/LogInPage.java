package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Log in with e-mail and password (mobile M-AUTH-04, web W-AUTH-02). */
public class LogInPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-AUTH-04").web(Locator.testId("W-AUTH-02"));

    public static final Locator EMAIL = Locator.testId("M-AUTH-04.email").web(Locator.testId("W-AUTH-02.email"));

    public static final Locator PASSWORD =
            Locator.testId("M-AUTH-04.password").web(Locator.testId("W-AUTH-02.password"));

    public static final Locator LOG_IN = Locator.testId("M-AUTH-04.log-in").web(Locator.testId("W-AUTH-02.log-in"));

    /** "E-mail or password is incorrect." under the password (M-AUTH-04.wrong-e-mail-or-password). */
    public static final Locator PASSWORD_ERROR =
            Locator.testId("M-AUTH-04.password.error").web(Locator.testId("W-AUTH-02.password-error"));

    /**
     * Mobile only: "You've been logged out" after a session that ended elsewhere
     * (M-AUTH-04.session-expired); never after the user's own logout.
     */
    public static final Locator SESSION_EXPIRED = Locator.testId("M-AUTH-04.session-expired");

    /** Web only: session ended, not verified, too many attempts, no connection. */
    public static final Locator BANNER = Locator.testId("W-AUTH-02.banner");

    public static final Locator FORGOT_PASSWORD =
            Locator.testId("M-AUTH-04.forgot-password").web(Locator.testId("W-AUTH-02.forgot-password"));

    public static final Locator CREATE_ACCOUNT =
            Locator.testId("M-AUTH-04.create-account").web(Locator.testId("W-AUTH-02.create-account"));

    /** Web only: Google's "Sign in with Google" button (C-GOOGLE-BUTTON), shown when Google is configured. */
    public static final Locator GOOGLE = Locator.testId("W-AUTH-02.google");
}
