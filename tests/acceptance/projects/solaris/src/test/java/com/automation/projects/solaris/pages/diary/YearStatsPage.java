package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Web only: the yearly statistics, the Stats tab of a cinema (W-STATS-01,
 * {@code /u/<username>?tab=stats&year=<year>}; FR-08.8, FR-08.9). The app's M-STATS-01 screen has
 * no way in yet (FR-08.9: the app opens this web page, FR-01.20).
 *
 * <p>TODO(locator): only the root has a test id; the rest is found inside it by role and the section
 * headings' ids ({@code stats-<title>}).
 */
public class YearStatsPage {

    private static final String ROOT = "[data-testid='W-STATS-01']";

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-STATS-01");

    public static final Locator STATS_TAB = Locator.css("#tab-stats");

    public static final Locator PREVIOUS_YEAR = Locator.css(ROOT + " button[aria-label='Previous year']");

    public static final Locator NEXT_YEAR = Locator.css(ROOT + " button[aria-label='Next year']");

    public static final Locator YEAR = Locator.css(ROOT + " select");

    /** Films, viewings and time watched; shown when the year has at least one viewing. */
    public static final Locator FIGURES = Locator.css(ROOT + " dl");

    public static final Locator PER_MONTH = Locator.css("#stats-viewings-per-month");

    public static final Locator RATINGS = Locator.css("#stats-ratings");

    public static final Locator TOP_GENRES = Locator.css("#stats-top-genres");

    public static final Locator TOP_DIRECTORS = Locator.css("#stats-top-directors");
}
