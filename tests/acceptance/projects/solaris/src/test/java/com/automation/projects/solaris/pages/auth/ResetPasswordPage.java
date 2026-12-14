package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Web only: set a new password from the reset e-mail, {@code /reset-password#token=…} (W-AUTH-08;
 * FR-01.12). The app has no reset screen: the e-mail link opens the web app.
 */
public class ResetPasswordPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-AUTH-08");

    public static final Locator NEW_PASSWORD = Locator.testId("W-AUTH-08.new-password");

    public static final Locator NEW_PASSWORD_ERROR = Locator.testId("W-AUTH-08.new-password-error");

    public static final Locator SAVE_PASSWORD = Locator.testId("W-AUTH-08.save-password");

    /** "Password saved": the way to Log in. */
    public static final Locator LOG_IN = Locator.testId("W-AUTH-08.log-in");

    /** "This link has expired" (an unknown, expired or used link): asks for a new one. */
    public static final Locator SEND_NEW_LINK = Locator.testId("W-AUTH-08.send-new-reset-link");
}
