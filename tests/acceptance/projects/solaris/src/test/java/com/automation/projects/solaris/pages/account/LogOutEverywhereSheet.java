package com.automation.projects.solaris.pages.account;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * "Log out of all devices?" (mobile bottom sheet M-ACCOUNT-01.log-out-of-all-devices, web dialog of
 * W-ACCOUNT-01; FR-01.11). The web dialog has no id of its own, so its confirm button is the anchor.
 */
public class LogOutEverywhereSheet {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-ACCOUNT-01.log-out-of-all-devices")
            .web(Locator.testId("W-ACCOUNT-01.confirm-log-out-everywhere"));

    public static final Locator CONFIRM = Locator.testId("M-ACCOUNT-01.log-out-everywhere-confirm")
            .web(Locator.testId("W-ACCOUNT-01.confirm-log-out-everywhere"));

    /** Mobile only: the web dialog's Cancel has no test id. */
    public static final Locator CANCEL = Locator.testId("M-ACCOUNT-01.log-out-everywhere-cancel");
}
