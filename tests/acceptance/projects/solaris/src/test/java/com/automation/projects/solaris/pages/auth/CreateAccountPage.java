package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Create account (web W-AUTH-03). Web only for now; the app's screen is M-AUTH-02. */
public class CreateAccountPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-AUTH-03");

    public static final Locator EMAIL = Locator.testId("W-AUTH-03.email");
    public static final Locator USERNAME = Locator.testId("W-AUTH-03.username");
    public static final Locator PASSWORD = Locator.testId("W-AUTH-03.password");
    public static final Locator CREATE_ACCOUNT = Locator.testId("W-AUTH-03.create-account");
    public static final Locator EMAIL_ERROR = Locator.testId("W-AUTH-03.email-error");
    public static final Locator USERNAME_ERROR = Locator.testId("W-AUTH-03.username-error");
    public static final Locator PASSWORD_ERROR = Locator.testId("W-AUTH-03.password-error");
}
