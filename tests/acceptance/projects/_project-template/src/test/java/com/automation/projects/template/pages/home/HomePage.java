package com.automation.projects.template.pages.home;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Screen shown after a successful login. */
public class HomePage {

    @PageAnchor
    public static final Locator WELCOME_TEXT = Locator.accessibilityId("");

    public static final Locator LOGOUT_BUTTON = Locator.accessibilityId("");
}
