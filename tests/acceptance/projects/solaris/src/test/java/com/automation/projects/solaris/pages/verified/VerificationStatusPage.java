package com.automation.projects.solaris.pages.verified;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The latest application's status (mobile M-VERIFIED-04, web W-VERIFIED-03; FR-03.2, FR-03.5). The
 * status card carries the design's state name, so only the current one is on the page.
 */
public class VerificationStatusPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-VERIFIED-04").web(Locator.testId("W-VERIFIED-03"));

    /** App only: the app bar's Back (SolarisAppBar), back to Settings after applying (#453). */
    public static final Locator BACK = Locator.accessibilityId("Back");

    public static final Locator PENDING =
            Locator.testId("M-VERIFIED-04.pending").web(Locator.testId("W-VERIFIED-03.pending"));
    public static final Locator APPROVED =
            Locator.testId("M-VERIFIED-04.approved").web(Locator.testId("W-VERIFIED-03.approved"));
    public static final Locator NOT_APPROVED =
            Locator.testId("M-VERIFIED-04.not-approved").web(Locator.testId("W-VERIFIED-03.not-approved"));
    /** The design's "blue tick removed" state; the app's card id is shorter. */
    public static final Locator BLUE_TICK_REMOVED =
            Locator.testId("M-VERIFIED-04.tick-removed").web(Locator.testId("W-VERIFIED-03.blue-tick-removed"));
    /** The Admin's note on a rejected application, or the reason a blue tick was removed. */
    public static final Locator REASON =
            Locator.testId("M-VERIFIED-04.reason").web(Locator.testId("W-VERIFIED-03.reason"));
    public static final Locator APPLY_AGAIN =
            Locator.testId("M-VERIFIED-04.apply-again").web(Locator.testId("W-VERIFIED-03.apply-again"));
}
