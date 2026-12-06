package com.automation.projects.solaris.pages.account;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** "Passkey added": the new passkey's name (web W-ACCOUNT-03.name-the-passkey; FR-01.16). */
public class NamePasskeyDialog {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ACCOUNT-03.name-the-passkey");

    /** Prefilled with the browser and system, e.g. "Chrome on Windows". */
    public static final Locator NAME = Locator.testId("W-ACCOUNT-03.name");

    /** Renames the passkey. */
    public static final Locator SAVE = Locator.testId("W-ACCOUNT-03.save");

    /** Keeps the name. */
    public static final Locator SKIP = Locator.testId("W-ACCOUNT-03.skip");
}
