package com.automation.projects.solaris.pages.settings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Settings → Privacy (web W-PRIVACY-01). Web only for now; the app's screen is M-PRIVACY-01. */
public class PrivacyPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-PRIVACY-01");

    public static final Locator PROFILE = Locator.testId("W-PRIVACY-01.profile");
    public static final Locator PROFILE_PUBLIC = Locator.testId("W-PRIVACY-01.profile-public");
    public static final Locator PROFILE_MATCHES_ONLY = Locator.testId("W-PRIVACY-01.profile-matches-only");
    public static final Locator PROFILE_PRIVATE = Locator.testId("W-PRIVACY-01.profile-private");
    public static final Locator DIARY = Locator.testId("W-PRIVACY-01.diary");
    public static final Locator REVIEWS = Locator.testId("W-PRIVACY-01.reviews");
    public static final Locator LISTS = Locator.testId("W-PRIVACY-01.lists");
    public static final Locator WATCHLIST = Locator.testId("W-PRIVACY-01.watchlist");
    public static final Locator STATS = Locator.testId("W-PRIVACY-01.stats");
    public static final Locator USE_RATINGS_FOR_TWINS = Locator.testId("W-PRIVACY-01.use-ratings-for-twins");
    public static final Locator SAVED = Locator.testId("W-PRIVACY-01.toast");
}
