package com.automation.projects.solaris.pages.settings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Settings → Privacy (web W-PRIVACY-01, mobile M-PRIVACY-01). The same class in authz-web (#146) and
 * authz-mobile (#147): fields without a mobile id are web only, the ones at the end mobile only.
 */
public class PrivacyPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PRIVACY-01").web(Locator.testId("W-PRIVACY-01"));

    public static final Locator PROFILE =
            Locator.testId("M-PRIVACY-01.profile").web(Locator.testId("W-PRIVACY-01.profile"));
    // Web: the level radios are sr-only inputs (Selenium: not displayed), so the steps tap their visible labels.
    public static final Locator PROFILE_PUBLIC =
            Locator.testId("M-PRIVACY-01.profile.public").web(radioLabel("W-PRIVACY-01.profile-public"));
    public static final Locator PROFILE_MATCHES_ONLY = Locator.testId("M-PRIVACY-01.profile.matches-only")
            .web(radioLabel("W-PRIVACY-01.profile-matches-only"));
    public static final Locator PROFILE_PRIVATE =
            Locator.testId("M-PRIVACY-01.profile.private").web(radioLabel("W-PRIVACY-01.profile-private"));
    public static final Locator DIARY = Locator.testId("M-PRIVACY-01.diary").web(Locator.testId("W-PRIVACY-01.diary"));
    public static final Locator REVIEWS =
            Locator.testId("M-PRIVACY-01.reviews").web(Locator.testId("W-PRIVACY-01.reviews"));
    public static final Locator LISTS = Locator.testId("M-PRIVACY-01.lists").web(Locator.testId("W-PRIVACY-01.lists"));
    public static final Locator WATCHLIST =
            Locator.testId("M-PRIVACY-01.watchlist").web(Locator.testId("W-PRIVACY-01.watchlist"));
    public static final Locator STATS =
            Locator.testId("M-PRIVACY-01.statistics").web(Locator.testId("W-PRIVACY-01.stats"));
    public static final Locator USE_RATINGS_FOR_TWINS = Locator.testId("M-PRIVACY-01.use-ratings-for-twins")
            .web(Locator.testId("W-PRIVACY-01.use-ratings-for-twins"));

    /** Web only: the app's "Privacy settings saved" is a snackbar without a test id. */
    public static final Locator SAVED = Locator.testId("W-PRIVACY-01.toast");

    /** Mobile only: "Limited by profile: …" or what the Diary level means. */
    public static final Locator DIARY_EXPLAIN = Locator.testId("M-PRIVACY-01.diary.explain");

    /** Mobile only: the rows that open M-PRIVACY-02. */
    public static final Locator PREVIEW_VISITOR = Locator.testId("M-PRIVACY-01.preview-visitor");

    public static final Locator PREVIEW_MATCH = Locator.testId("M-PRIVACY-01.preview-match");

    /** The {@code <label>} around a web radio input with this test id. */
    private static Locator radioLabel(String testId) {
        return Locator.xpath("//label[.//input[@data-testid='" + testId + "']]");
    }
}
