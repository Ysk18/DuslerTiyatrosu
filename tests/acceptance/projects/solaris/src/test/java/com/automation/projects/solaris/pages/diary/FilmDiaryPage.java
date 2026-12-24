package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The diary's parts of a film's page (mobile M-FILM-01, web W-FILM-01, owned by catalog): the
 * viewer's rating, the watchlist button and "Log this film" (FR-08.1, FR-08.2, FR-08.6), then the
 * Solaris average and the reviews (FR-08.7). On the web they come with #161, in the app with #163;
 * until those are merged the scenarios that use this page are {@code @pending}.
 *
 * <p>The page is named for the diary so that it does not clash with a catalog page class of the
 * film page.
 */
public class FilmDiaryPage {

    private static final String WEB_REVIEWS = "//*[@data-testid='W-FILM-01.reviews']";

    /**
     * Web: the film page has no root test id, so the anchor is its Reviews section, shown to guests
     * too. TODO(locator): {@code data-testid="W-FILM-01"} on the film page's root (catalog's
     * {@code FilmPage.tsx}, owner @akifdundar).
     */
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-FILM-01").web(Locator.testId("W-FILM-01.reviews"));

    /** "Log this film", for a signed-in viewer only. */
    public static final Locator LOG_FILM =
            Locator.testId("M-FILM-01.log-film").web(Locator.testId("W-FILM-01.log-film"));

    // ---- App only: the viewer's rating and watchlist (the web film page has neither yet) ----

    public static final Locator RATING = Locator.testId("C-RATING-CONTROL");

    public static final Locator RATING_4 = Locator.testId("C-RATING-CONTROL.star-4");

    /** Tapping the chosen 4th star again makes it half (RatingInput has no half-star targets). */
    public static final Locator RATING_3_5 = Locator.testId("C-RATING-CONTROL.star-4");

    /** Removes the current rating; shown only while the film is rated. */
    public static final Locator CLEAR_RATING = Locator.testId("C-RATING-CONTROL.clear");

    /** "Your rating: 3.5" under the stars: the id names the rating shown. */
    public static final Locator YOUR_RATING_3_5 = Locator.testId("C-RATING-CONTROL.value.stars-3-5");

    /** "Not rated" under the stars. */
    public static final Locator NOT_RATED = Locator.testId("C-RATING-CONTROL.value.not-rated");

    public static final Locator WATCHLIST = Locator.testId("C-WATCHLIST-BUTTON.toggle");

    /**
     * The watchlist button while the film is not on the watchlist ("Add to watchlist").
     * TODO(locator): the button's state is only in its text. A state id ({@code C-WATCHLIST-BUTTON.add}
     * / {@code .on}) inside the button would split its semantics node, and one around it would rebuild
     * the button on every change and lose its focus: needs a decision (e.g. {@code toggled} semantics).
     */
    public static final Locator ADD_TO_WATCHLIST = Locator.xpath(
                    "//*[@text='Add to watchlist' or @content-desc='Add to watchlist']")
            .ios(Locator.iosPredicate("label == 'Add to watchlist'"));

    /** The watchlist button while the film is on the watchlist. TODO(locator): as above. */
    public static final Locator ON_WATCHLIST = Locator.xpath(
                    "//*[@text='On your watchlist' or @content-desc='On your watchlist']")
            .ios(Locator.iosPredicate("label == 'On your watchlist'"));

    // ---- The Solaris average and the reviews (FR-08.7) ----

    public static final Locator REVIEWS = Locator.testId("C-FILM-REVIEWS").web(Locator.testId("W-FILM-01.reviews"));

    /** The Solaris average, shown once the film has a rating (app label "4 stars out of 5, from 1 rating"). */
    public static final Locator AVERAGE =
            Locator.testId("C-FILM-REVIEWS.average").web(Locator.testId("W-FILM-01.average"));

    /** "Show spoiler" of a spoiler review (app ids {@code C-FILM-REVIEWS.review-<id>.show-spoiler}). */
    public static final Locator SHOW_SPOILER = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"C-FILM-REVIEWS.review-.+.show-spoiler\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'C-FILM-REVIEWS.review-' AND name ENDSWITH '.show-spoiler'"))
            .web(Locator.xpath(WEB_REVIEWS + "//button[starts-with(@aria-label,'Spoiler:')]"));

    /** The text of the diary scenarios' review ("Acceptance check …", see {@link DiaryPage#REVIEW_TEXT}). */
    public static final Locator REVIEW_TEXT = Locator.xpath(
                    "//*[contains(@text,'Acceptance check') or contains(@content-desc,'Acceptance check')]")
            .ios(Locator.iosPredicate("label CONTAINS 'Acceptance check'"))
            .web(Locator.xpath(WEB_REVIEWS + "//p[contains(.,'Acceptance check')]"));

    /** "Edit in your diary" under the viewer's own review: it opens their diary. */
    public static final Locator EDIT_IN_DIARY = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"C-FILM-REVIEWS.review-.+.edit-in-diary\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'C-FILM-REVIEWS.review-' AND name ENDSWITH '.edit-in-diary'"))
            .web(Locator.xpath(WEB_REVIEWS + "//a[normalize-space()='Edit in your diary']"));
}
