package com.automation.projects.solaris.pages.system;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Shown for an address that matches no page (mobile M-SYSTEM-01; the web mirrors the ID as
 * W-SYSTEM-01, since the design has no web frame for it).
 */
public class NotFoundPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SYSTEM-01").web(Locator.testId("W-SYSTEM-01"));

    /** Mobile "Go back", web "Back to the lobby". */
    public static final Locator BACK =
            Locator.testId("M-SYSTEM-01.go-back").web(Locator.testId("W-SYSTEM-01.back-to-lobby"));
}
