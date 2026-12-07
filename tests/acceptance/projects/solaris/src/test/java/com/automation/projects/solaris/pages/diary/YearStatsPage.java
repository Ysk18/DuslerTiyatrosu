package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Web only: the yearly statistics, the Stats tab of a cinema (W-STATS-01,
 * {@code /u/<username>?tab=stats&year=<year>}; FR-08.8, FR-08.9). The app's M-STATS-01 screen has
 * no way in yet (FR-08.9: the app opens this web page, FR-01.20).
 */
public class YearStatsPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-STATS-01");

    /** The cinema's Stats tab (the tabs are found by their element ids, {@code tab-<section>}). */
    public static final Locator STATS_TAB = Locator.css("#tab-stats");

    public static final Locator PREVIOUS_YEAR = Locator.testId("W-STATS-01.previous-year");

    public static final Locator NEXT_YEAR = Locator.testId("W-STATS-01.next-year");

    public static final Locator YEAR = Locator.testId("W-STATS-01.year");

    /** Films, viewings and time watched; shown when the year has at least one viewing. */
    public static final Locator FIGURES = Locator.testId("W-STATS-01.figures");

    public static final Locator PER_MONTH = Locator.testId("W-STATS-01.viewings-per-month");

    public static final Locator RATINGS = Locator.testId("W-STATS-01.ratings");

    public static final Locator TOP_GENRES = Locator.testId("W-STATS-01.top-genres");

    public static final Locator TOP_DIRECTORS = Locator.testId("W-STATS-01.top-directors");
}
