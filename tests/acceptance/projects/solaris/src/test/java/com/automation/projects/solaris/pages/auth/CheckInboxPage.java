package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Check your inbox (web W-AUTH-04), after sign-up and after "Forgot password". */
public class CheckInboxPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-AUTH-04");

    public static final Locator RESEND_LINK = Locator.testId("W-AUTH-04.resend-link");
}
