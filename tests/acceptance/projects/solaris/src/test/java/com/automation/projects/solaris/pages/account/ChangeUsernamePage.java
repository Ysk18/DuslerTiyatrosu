package com.automation.projects.solaris.pages.account;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Change username (mobile screen M-ACCOUNT-02; on the web a dialog of the account page whose ids are
 * {@code W-ACCOUNT-01.*}, so its field is the anchor there; FR-01.14).
 */
public class ChangeUsernamePage {

    @PageAnchor
    public static final Locator SCREEN =
            Locator.testId("M-ACCOUNT-02").web(Locator.testId("W-ACCOUNT-01.new-username"));

    public static final Locator USERNAME =
            Locator.testId("M-ACCOUNT-02.username").web(Locator.testId("W-ACCOUNT-01.new-username"));

    /** The rule that was broken ("3–30 characters: a–z, 0–9 and _") or "That username is taken." */
    public static final Locator USERNAME_ERROR =
            Locator.testId("M-ACCOUNT-02.username-error").web(Locator.testId("W-ACCOUNT-01.new-username-error"));

    public static final Locator SAVE = Locator.testId("M-ACCOUNT-02.save").web(Locator.testId("W-ACCOUNT-01.save-username"));
}
