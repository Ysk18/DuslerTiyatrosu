package com.automation.projects.solaris.pages.account;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** "Add a passkey" while the browser asks (web W-ACCOUNT-03.add-a-passkey-browser; FR-01.16). */
public class AddPasskeyDialog {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ACCOUNT-03.add-a-passkey-browser");

    /** Stops the browser asking and closes the dialog. */
    public static final Locator CANCEL = Locator.testId("W-ACCOUNT-03.cancel");
}
