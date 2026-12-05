package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** My cinema, the Profile tab (mobile M-PROFILE-02); only what the settings scenarios need. */
public class MyCinemaPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PROFILE-02");

    /** The settings icon in the app bar, which opens M-SETTINGS-01. */
    public static final Locator SETTINGS = Locator.testId("M-PROFILE-02.settings");
}
