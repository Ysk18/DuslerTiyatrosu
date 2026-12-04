package com.automation.core.pages.sample.login;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;
import com.automation.core.pages.sample.BaseAppPage;

public class LoginPage extends BaseAppPage {
    @PageAnchor
    public static final Locator USERNAME_FIELD = Locator.accessibilityId("username");
    public static final Locator PASSWORD_FIELD = Locator.accessibilityId("password");
    public static final Locator LOGIN_BUTTON = Locator.accessibilityId("");
    public static final String NOT_A_LOCATOR = "ignored";
}
