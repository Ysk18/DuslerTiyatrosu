package com.automation.projects.solaris.pages.verified;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * What the blue tick is, before the first application (mobile M-VERIFIED-02, web W-VERIFIED-01 at
 * /settings/verified; FR-03.1).
 */
public class VerifiedIntroPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-VERIFIED-02").web(Locator.testId("W-VERIFIED-01"));

    public static final Locator APPLY =
            Locator.testId("M-VERIFIED-02.apply").web(Locator.testId("W-VERIFIED-01.apply"));
}
