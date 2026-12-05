package com.automation.projects.solaris.pages.home;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Home, the lobby of Solaris (web W-HOME-01, mobile M-HOME-01). */
public class HomePage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-HOME-01").web(Locator.testId("W-HOME-01"));

    /** Web only for now: whether the API and its database answer ("ok (database: ok)"). */
    public static final Locator API_STATUS = Locator.testId("W-HOME-01.api-status");

    /** Mobile only: the Profile tab of the bottom navigation (C-BOTTOM-NAV). */
    public static final Locator PROFILE_TAB = Locator.testId("C-BOTTOM-NAV.profile");
}
