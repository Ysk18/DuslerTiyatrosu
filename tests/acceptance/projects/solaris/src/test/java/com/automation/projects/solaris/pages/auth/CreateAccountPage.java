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
}
