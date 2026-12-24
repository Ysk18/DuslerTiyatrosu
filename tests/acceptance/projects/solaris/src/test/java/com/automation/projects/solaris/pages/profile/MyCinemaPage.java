package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * My cinema, the Profile tab (mobile M-PROFILE-02, web W-PROFILE-05): the owner's own lobby. Web locators come from
 * {@code apps/web/src/features/profile/CinemaPage.tsx} and {@code ProfilePhoto.tsx}, mobile ones from
 * {@code apps/mobile/lib/features/profile/cinema_screen.dart}, {@code photo_editor.dart} and {@code cinema_tabs.dart}.
 */
public class MyCinemaPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PROFILE-02").web(Locator.testId("W-PROFILE-05"));

    /** The settings icon in the app bar, which opens M-SETTINGS-01. */
    public static final Locator SETTINGS = Locator.testId("M-PROFILE-02.settings");

    /** Web: the display name, or the username when none is set. Mobile: "<username>’s cinema" (until #164). */
    public static final Locator NAME = Locator.testId("M-PROFILE-02.name").web(Locator.testId("W-PROFILE-05.name"));

    /** "@username". Mobile from #164 on. */
    public static final Locator USERNAME =
            Locator.testId("M-PROFILE-02.username").web(Locator.testId("W-PROFILE-05.username"));

    /** The bio, or "Add a line about your taste" for the owner when it is empty. Mobile from #164 on. */
    public static final Locator BIO = Locator.testId("M-PROFILE-02.bio").web(Locator.testId("W-PROFILE-05.bio"));

    /** "Edit name and bio". Mobile from #164 on. */
    public static final Locator EDIT_ABOUT =
            Locator.testId("M-PROFILE-02.edit-about").web(Locator.testId("W-PROFILE-05.edit-cinema"));

    /** The owner's photo button: the file picker on the web, the photo sheet (M-PROFILE-03) in the app. */
    public static final Locator CHANGE_PHOTO = Locator.testId("M-PROFILE-02.change-photo")
            .web(Locator.css("button[aria-label=\"Change your profile photo\"]"));

    /** Mobile only: the photo itself (a letter when there is no photo). */
    public static final Locator PHOTO = Locator.testId("M-PROFILE-02.photo");

    /** Web only: the default image of a profile without a photo ("<username> has no profile photo"). */
    public static final Locator DEFAULT_PHOTO =
            Locator.css("[role=\"img\"][aria-label$=\" has no profile photo\"]");

    /** Web only: "Remove photo" under the photo. In the app it is a row of the photo sheet (ProfilePhotoPage.REMOVE). */
    public static final Locator REMOVE_PHOTO = Locator.testId("W-PROFILE-02.remove");

    public static final Locator EDIT_FAVORITES =
            Locator.testId("M-PROFILE-02.edit-favorites").web(Locator.testId("W-PROFILE-05.edit-favorites"));

    /** Mobile only: the four favorite frames, filled or "Empty frame". */
    public static final Locator FAVORITE_1 = Locator.testId("M-PROFILE-02.favorite-1");

    public static final Locator FAVORITE_2 = Locator.testId("M-PROFILE-02.favorite-2");
    public static final Locator FAVORITE_3 = Locator.testId("M-PROFILE-02.favorite-3");
    public static final Locator FAVORITE_4 = Locator.testId("M-PROFILE-02.favorite-4");

    /** Web only: the poster of the seeded film Inception in the favorites row (image, or title frame). */
    public static final Locator FAVORITE_INCEPTION = Locator.css(
            "section[aria-labelledby=\"favorites-heading\"] [aria-label=\"Inception\"],"
                    + " section[aria-labelledby=\"favorites-heading\"] img[alt=\"Inception\"]");

    /** The section tabs (web buttons with ids tab-<section>). */
    public static final Locator WATCHED_TAB = Locator.testId("M-PROFILE-02.tab-watched").web(Locator.css("#tab-watched"));

    public static final Locator DIARY_TAB = Locator.testId("M-PROFILE-02.tab-diary").web(Locator.css("#tab-diary"));
    public static final Locator WATCHLIST_TAB =
            Locator.testId("M-PROFILE-02.tab-watchlist").web(Locator.css("#tab-watchlist"));
    public static final Locator LISTS_TAB = Locator.testId("M-PROFILE-02.tab-lists").web(Locator.css("#tab-lists"));

    public static final Locator NEW_LIST =
            Locator.testId("M-PROFILE-02.new-list").web(Locator.testId("W-LISTS-02.new-list"));

    /**
     * Mobile only: "Your year in film · Opens in browser" (design state M-PROFILE-02.web-statistics), which opens the
     * web statistics with a one-time code (FR-01.20, {@code year_in_film_card.dart}).
     */
    public static final Locator WEB_STATISTICS = Locator.testId("M-PROFILE-02.year-in-film");
    /** Web only: the first list card of the lobby's Lists section. The app keys each card by list id (.list-<id>). */
    public static final Locator FIRST_LIST = Locator.css("[data-testid='W-PROFILE-05.lists'] a[href^=\"/lists/\"]");
}
