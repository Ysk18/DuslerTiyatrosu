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

    /** Web: the relation button (C-RELATION-BUTTON) of the visited cinema (FR-09.4). */
    public static final Locator SEND_REQUEST = Locator.testId("C-RELATION-BUTTON.send");
    /** "Request sent": also after the other user declined, which is never told (BG-SOC-05). */
    public static final Locator WITHDRAW = Locator.testId("C-RELATION-BUTTON.withdraw");

    /** The blue tick of a verified account (FR-03.4). */
    public static final Locator VERIFIED =
            Locator.testId("M-PROFILE-01.verified").web(Locator.testId("W-PROFILE-01.verified"));

    public static final Locator FAVORITE_1 = Locator.testId("M-PROFILE-01.favorite-1");

    public static final Locator WATCHED_TAB = Locator.testId("M-PROFILE-01.tab-watched").web(Locator.css("#tab-watched"));
    public static final Locator LISTS_TAB = Locator.testId("M-PROFILE-01.tab-lists").web(Locator.css("#tab-lists"));

    /** Web only: the first list card of the lobby's Lists section. */
    public static final Locator FIRST_LIST = Locator.css("[data-testid='W-PROFILE-01.lists'] a[href^=\"/lists/\"]");

    /**
     * The ⋯ "More options" button (W-PROFILE-01.profile-menu, C-SAFETY-MENU), for a signed-in visitor only. The app's
     * ids follow its SafetyMenuButton ({@code <id>.report}, {@code <id>.block}) for when M-PROFILE-01 shows it.
     */
    public static final Locator MORE = Locator.testId("M-PROFILE-01.more").web(Locator.testId("W-PROFILE-01.more"));
    /** The menu's entries: Share cinema (web only for now), Report @name, Block @name. */
    public static final Locator SHARE = Locator.testId("W-PROFILE-01.more.share");
    public static final Locator REPORT =
            Locator.testId("M-PROFILE-01.more.report").web(Locator.testId("W-PROFILE-01.more.report"));
    public static final Locator BLOCK =
            Locator.testId("M-PROFILE-01.more.block").web(Locator.testId("W-PROFILE-01.more.block"));
    /** "<username> keeps this section private." in the open tab. */
    public static final Locator SECTION_PRIVATE =
            Locator.testId("M-PROFILE-01.section-private").web(Locator.testId("W-PROFILE-01.section-private"));
}
