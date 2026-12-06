package com.automation.projects.solaris.pages.account;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** "Remove {name}?" (web W-ACCOUNT-03.remove-a-passkey; FR-01.16). */
public class RemovePasskeyDialog {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ACCOUNT-03.remove-a-passkey");

    /** Keeps the passkey. */
    public static final Locator CANCEL = Locator.testId("W-ACCOUNT-03.cancel");

    /** "Remove passkey". */
    public static final Locator REMOVE = Locator.testId("W-ACCOUNT-03.remove");
}
