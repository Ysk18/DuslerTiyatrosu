package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Check your inbox after signing up or asking for a reset link (mobile M-AUTH-03, web W-AUTH-04). */
public class CheckInboxPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-AUTH-03").web(Locator.testId("W-AUTH-04"));

    public static final Locator RESEND =
            Locator.testId("M-AUTH-03.resend").web(Locator.testId("W-AUTH-04.resend-link"));

    public static final Locator LOG_IN =
            Locator.testId("M-AUTH-03.log-in").web(Locator.testId("W-AUTH-04.back-to-log-in"));
}
