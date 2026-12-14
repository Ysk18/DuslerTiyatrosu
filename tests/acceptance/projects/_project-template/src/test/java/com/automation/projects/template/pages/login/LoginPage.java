package com.automation.projects.template.pages.login;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Login screen. Each constant is one element; its name is what feature files use
 * ("USERNAME_FIELD"). Fill in the accessibility ids once the app is available.
 */
public class LoginPage {

    /** @PageAnchor: proves this page is on screen ("I should be on "LoginPage" page"). */
    @PageAnchor
    public static final Locator USERNAME_FIELD = Locator.accessibilityId("");

    public static final Locator PASSWORD_FIELD = Locator.accessibilityId("");

    public static final Locator LOGIN_BUTTON = Locator.accessibilityId("");

    // Different id on iOS? Add an override:
    // public static final Locator FORGOT_PASSWORD = Locator.accessibilityId("forgot_password")
    //         .ios(Locator.iosPredicate("label == 'Forgot password?'"));
}
