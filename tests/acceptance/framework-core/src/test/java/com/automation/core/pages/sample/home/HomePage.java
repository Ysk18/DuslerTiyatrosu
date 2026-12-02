package com.automation.core.pages.sample.home;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.Page;

@Page("Home")
public class HomePage {
    public static final Locator WELCOME_TEXT = Locator.accessibilityId("welcome")
            .ios(Locator.iosPredicate("label == 'Welcome'"));
}
