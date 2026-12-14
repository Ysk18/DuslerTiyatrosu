package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * "Your account is suspended", which replaces the whole app while the account is suspended (mobile
 * M-AUTH-08, web W-AUTH-09; FR-02.10).
 */
public class SuspendedPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-AUTH-08").web(Locator.testId("W-AUTH-09"));

    public static final Locator LOG_OUT = Locator.testId("M-AUTH-08.log-out").web(Locator.testId("W-AUTH-09.log-out"));
}
