package com.automation.projects.solaris.pages.admin;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Verification requests in the admin panel (web W-ADMIN-08) at /admin/verification, one application
 * open at /admin/verification/{id}. Web only (FR-04.8); decisions FR-04.6.
 */
public class VerificationRequestsPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ADMIN-08");

    /** The open application. */
    public static final Locator PANEL = Locator.testId("W-ADMIN-08.panel");
    public static final Locator APPROVE = Locator.testId("W-ADMIN-08.approve");
    /** Opens the optional note, then "Reject application" decides. */
    public static final Locator REJECT = Locator.testId("W-ADMIN-08.reject");
    public static final Locator NOTE = Locator.testId("W-ADMIN-08.note");
    public static final Locator REJECT_CONFIRM = Locator.testId("W-ADMIN-08.reject-confirm");
    public static final Locator APPROVED_TOAST = Locator.testId("W-ADMIN-08.approved-toast");
    public static final Locator REJECTED_TOAST = Locator.testId("W-ADMIN-08.rejected-toast");
    /** Another Admin decided first. */
    public static final Locator ALREADY_DECIDED = Locator.testId("W-ADMIN-08.already-decided");
}
