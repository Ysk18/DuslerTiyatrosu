package com.automation.projects.solaris.pages.account;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * "Delete your account?" (mobile bottom sheet of M-ACCOUNT-01, web dialog W-ACCOUNT-01.delete-dialog;
 * FR-01.19): confirmed with the password. The app sheet has no id of its own, so its field is the anchor.
 */
public class DeleteAccountSheet {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-ACCOUNT-01.delete-confirmation")
            .web(Locator.testId("W-ACCOUNT-01.delete-dialog"));

    /** The password (or, for an account without one, the username). */
    public static final Locator CONFIRMATION = Locator.testId("M-ACCOUNT-01.delete-confirmation")
            .web(Locator.testId("W-ACCOUNT-01.delete-confirmation"));

    /** "Your password is incorrect. Nothing was deleted." */
    public static final Locator CONFIRMATION_ERROR = Locator.testId("M-ACCOUNT-01.delete-confirmation-error")
            .web(Locator.testId("W-ACCOUNT-01.delete-confirmation-error"));

    public static final Locator DELETE =
            Locator.testId("M-ACCOUNT-01.delete-confirm").web(Locator.testId("W-ACCOUNT-01.confirm-delete"));

    /** Mobile only: the web dialog's Cancel has no test id. */
    public static final Locator CANCEL = Locator.testId("M-ACCOUNT-01.delete-cancel");
}
