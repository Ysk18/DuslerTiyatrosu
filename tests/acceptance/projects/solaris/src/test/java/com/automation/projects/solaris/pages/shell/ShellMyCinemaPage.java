package com.automation.projects.solaris.pages.shell;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The logged-in user's own cinema (W-PROFILE-05, profile's CinemaPage.tsx at {@code /u/:username}),
 * only as far as the shell scenarios need it: that the right page loaded. The profile scenarios
 * have their own page class for its content.
 */
public class ShellMyCinemaPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-PROFILE-05");

    /** "@username" under the name. */
    public static final Locator USERNAME = Locator.testId("W-PROFILE-05.username");
}
