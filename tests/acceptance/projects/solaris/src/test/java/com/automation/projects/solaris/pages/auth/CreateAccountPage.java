package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Create account with e-mail, username and password (mobile M-AUTH-02, web W-AUTH-03). */
public class CreateAccountPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-AUTH-02").web(Locator.testId("W-AUTH-03"));

    public static final Locator EMAIL = Locator.testId("M-AUTH-02.email").web(Locator.testId("W-AUTH-03.email"));

    public static final Locator USERNAME =
            Locator.testId("M-AUTH-02.username").web(Locator.testId("W-AUTH-03.username"));

    public static final Locator PASSWORD =
            Locator.testId("M-AUTH-02.password").web(Locator.testId("W-AUTH-03.password"));

    public static final Locator CREATE_ACCOUNT =
            Locator.testId("M-AUTH-02.create-account").web(Locator.testId("W-AUTH-03.create-account"));

    public static final Locator EMAIL_ERROR =
            Locator.testId("M-AUTH-02.email-error").web(Locator.testId("W-AUTH-03.email-error"));

    public static final Locator USERNAME_ERROR =
            Locator.testId("M-AUTH-02.username-error").web(Locator.testId("W-AUTH-03.username-error"));

    public static final Locator PASSWORD_ERROR =
            Locator.testId("M-AUTH-02.password-error").web(Locator.testId("W-AUTH-03.password-error"));

    /** "Continue with Google" / Google's "Sign up with Google" button, above "or with e-mail". */
    public static final Locator GOOGLE = Locator.testId("M-AUTH-02.google").web(Locator.testId("W-AUTH-03.google"));
}
