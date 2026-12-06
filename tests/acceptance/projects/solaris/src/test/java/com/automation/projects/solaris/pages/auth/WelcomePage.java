package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Welcome: the first screen of a logged-out user (mobile M-AUTH-01; web landing W-AUTH-01 at the
 * root address). Test ids follow the design IDs: {@code <screen ID>} for the screen and
 * {@code <screen ID>.<element>} inside it ({@code apps/mobile/CLAUDE.md}, {@code apps/web/CLAUDE.md}).
 */
public class WelcomePage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-AUTH-01").web(Locator.testId("W-AUTH-01"));

    public static final Locator CREATE_ACCOUNT =
            Locator.testId("M-AUTH-01.create-account").web(Locator.testId("W-AUTH-01.create-account"));

    public static final Locator LOG_IN = Locator.testId("M-AUTH-01.log-in").web(Locator.testId("W-AUTH-01.log-in"));

    /** App only: "Continue with Google" (M-AUTH-01; the web landing page has no Google button). */
    public static final Locator GOOGLE = Locator.testId("M-AUTH-01.google");
}
