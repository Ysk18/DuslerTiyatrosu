package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Forgot password: ask for a reset link by e-mail (mobile M-AUTH-07, web W-AUTH-05; FR-01.12). */
public class ForgotPasswordPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-AUTH-07").web(Locator.testId("W-AUTH-05"));

    public static final Locator EMAIL = Locator.testId("M-AUTH-07.email").web(Locator.testId("W-AUTH-05.email"));

    public static final Locator EMAIL_ERROR =
            Locator.testId("M-AUTH-07.email-error").web(Locator.testId("W-AUTH-05.email-error"));

    public static final Locator SEND_LINK =
            Locator.testId("M-AUTH-07.send-link").web(Locator.testId("W-AUTH-05.send-link"));

    /** Web only: "Back to log in". */
    public static final Locator LOG_IN = Locator.testId("W-AUTH-05.log-in");
}
