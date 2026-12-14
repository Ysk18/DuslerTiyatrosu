package com.automation.projects.solaris.pages.account;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Change password from the account settings (mobile screen M-ACCOUNT-03, web dialog W-ACCOUNT-02; FR-01.13). */
public class ChangePasswordPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-ACCOUNT-03").web(Locator.testId("W-ACCOUNT-02"));

    public static final Locator CURRENT_PASSWORD =
            Locator.testId("M-ACCOUNT-03.current-password").web(Locator.testId("W-ACCOUNT-02.current-password"));

    /** "Your current password is incorrect." */
    public static final Locator CURRENT_PASSWORD_ERROR = Locator.testId("M-ACCOUNT-03.current-password-error")
            .web(Locator.testId("W-ACCOUNT-02.current-password-error"));

    public static final Locator NEW_PASSWORD =
            Locator.testId("M-ACCOUNT-03.new-password").web(Locator.testId("W-ACCOUNT-02.new-password"));

    public static final Locator NEW_PASSWORD_ERROR =
            Locator.testId("M-ACCOUNT-03.new-password-error").web(Locator.testId("W-ACCOUNT-02.new-password-error"));

    public static final Locator CHANGE_PASSWORD =
            Locator.testId("M-ACCOUNT-03.change-password").web(Locator.testId("W-ACCOUNT-02.change-password"));
}
