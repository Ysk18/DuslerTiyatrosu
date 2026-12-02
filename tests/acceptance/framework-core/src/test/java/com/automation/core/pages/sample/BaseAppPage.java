package com.automation.core.pages.sample;

import com.automation.core.pages.Locator;

/** Abstract base page: not registered itself, but its elements are inherited. */
public abstract class BaseAppPage {
    public static final Locator BACK_BUTTON = Locator.accessibilityId("back");
}
