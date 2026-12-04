package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Someone else's cinema (mobile M-PROFILE-01, web W-PROFILE-01) at {@code /u/<username>}, as a guest or another
 * user sees it: the same lobby as {@link MyCinemaPage} without the owner's controls. Locators from
 * {@code CinemaPage.tsx} / {@code CinemaTabs.tsx} (web) and {@code cinema_screen.dart} (mobile).
 */
public class VisitedCinemaPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PROFILE-01").web(Locator.testId("W-PROFILE-01"));

    public static final Locator NAME = Locator.testId("M-PROFILE-01.name").web(Locator.testId("W-PROFILE-01.name"));

    /** "@username". Mobile from #164 on. */
    public static final Locator USERNAME =
            Locator.testId("M-PROFILE-01.username").web(Locator.testId("W-PROFILE-01.username"));

    /** Shown to visitors only when the owner wrote one. Mobile from #164 on. */
    public static final Locator BIO = Locator.testId("M-PROFILE-01.bio").web(Locator.testId("W-PROFILE-01.bio"));

    /** Mobile: the photo (a letter when there is none). Web: the default image of a profile without a photo. */
    public static final Locator PHOTO = Locator.testId("M-PROFILE-01.photo")
            .web(Locator.css("[role=\"img\"][aria-label$=\" has no profile photo\"]"));

    /** The blue tick of a verified account (#166, open). */
    public static final Locator VERIFIED =
            Locator.testId("M-PROFILE-01.verified").web(Locator.testId("W-PROFILE-01.verified"));

    public static final Locator FAVORITE_1 = Locator.testId("M-PROFILE-01.favorite-1");

    public static final Locator WATCHED_TAB = Locator.testId("M-PROFILE-01.tab-watched").web(Locator.css("#tab-watched"));
    public static final Locator LISTS_TAB = Locator.testId("M-PROFILE-01.tab-lists").web(Locator.css("#tab-lists"));

    /** Web only: the first list card of the open Lists tab. */
    public static final Locator FIRST_LIST = Locator.css("#panel-lists a[href^=\"/lists/\"]");

    // TODO(locator): "<username> keeps this section private." (web LoadState/EmptyState in parts.tsx, mobile
    // PagedSection in profile_parts.dart) has no test id; suggested W-PROFILE-01.section-private / M-PROFILE-01.….
    public static final Locator SECTION_PRIVATE = Locator.testId("");
}
