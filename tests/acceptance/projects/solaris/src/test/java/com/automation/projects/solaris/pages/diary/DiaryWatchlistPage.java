package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The Watchlist tab of one's own cinema (mobile M-PROFILE-02, web W-PROFILE-05,
 * {@code /u/<username>?tab=watchlist}), as the watchlist scenarios of the diary see it (FR-08.6).
 * The cinema itself is the profile area's page; this class has only what FR-08.6 checks.
 */
public class DiaryWatchlistPage {

    /** My cinema; on the web the Watchlist tab's panel. */
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PROFILE-02").web(Locator.css("#panel-watchlist"));

    public static final Locator WATCHLIST_TAB =
            Locator.testId("M-PROFILE-02.tab-watchlist").web(Locator.css("#tab-watchlist"));

    /**
     * The diary film (Arrival, TMDB id 329865 = {@code diary.film.id}) on the watchlist. Web: its
     * "Remove" button, shown to the owner only.
     */
    public static final Locator DIARY_FILM = Locator.testId("M-PROFILE-02.watchlist-329865")
            .web(Locator.css("#panel-watchlist button[aria-label='Remove from watchlist: Arrival']"));
}
