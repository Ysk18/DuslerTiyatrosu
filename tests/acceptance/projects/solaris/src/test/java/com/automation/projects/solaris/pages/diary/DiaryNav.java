package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;

/**
 * App only: the tabs of the bottom navigation (C-BOTTOM-NAV) that the diary scenarios use, written
 * as {@code DiaryNav.SEARCH_TAB} from any screen. Kept with the diary pages so that it does not clash
 * with a shared navigation page another area adds (#147 adds {@code HomePage.PROFILE_TAB}). A tab
 * keeps its screens: going back to Search shows the film page that was open there.
 */
public class DiaryNav {

    public static final Locator SEARCH_TAB = Locator.testId("C-BOTTOM-NAV.search");

    public static final Locator PROFILE_TAB = Locator.testId("C-BOTTOM-NAV.profile");
}
