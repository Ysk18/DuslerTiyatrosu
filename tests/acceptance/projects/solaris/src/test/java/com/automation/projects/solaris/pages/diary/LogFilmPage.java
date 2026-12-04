package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Log a film (mobile M-DIARY-01, a full screen; web W-DIARY-01, the "Log a film" dialog): find the
 * film, then the watch date (today by default, never later), an optional half-star rating, the
 * rewatch mark and, in the app only, an optional review (FR-08.1, FR-08.2, FR-08.3). Opened from a
 * film's page the film is already chosen.
 *
 * <p>TODO(locator): the web dialog has no test ids yet; its elements are found inside the open dialog
 * by role and type (proposed: {@code W-DIARY-01}, {@code W-DIARY-01.search}, {@code .rating},
 * {@code .rewatch}, {@code .save}, {@code .error}).
 */
public class LogFilmPage {

    private static final String DIALOG = "//div[@role='dialog'][.//h2[normalize-space()='Log a film']]";

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-DIARY-01").web(Locator.xpath(DIALOG));

    /** The film search; hidden once a film is chosen. */
    public static final Locator FILM_SEARCH =
            Locator.testId("M-DIARY-01.search").web(Locator.css("[role='dialog'] input[type='search']"));

    /** The first search result (app ids are {@code M-DIARY-01.result-<film id>}). */
    public static final Locator FIRST_RESULT = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-DIARY-01.result-[0-9]+\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-DIARY-01.result-'"))
            .web(Locator.css("[role='dialog'] ul button"));

    /** "Change" next to the chosen film (not shown when the log was opened from the film's page). */
    public static final Locator CHANGE_FILM = Locator.testId("M-DIARY-01.change-film")
            .web(Locator.xpath(DIALOG + "//button[normalize-space()='Change']"));

    /** The watch date: today by default; the app's date picker and the web field stop at today. */
    public static final Locator DATE =
            Locator.testId("M-DIARY-01.date").web(Locator.css("[role='dialog'] input[type='date']"));

    /** The rating: the app's stars, the web's "Rating" list. */
    public static final Locator RATING =
            Locator.testId("M-DIARY-01.rating.stars-5").web(Locator.css("[role='dialog'] select"));

    public static final Locator RATING_4 = Locator.testId("M-DIARY-01.rating.stars-4")
            .web(Locator.css("[role='dialog'] select option[value='4']"));

    public static final Locator RATING_3_5 = Locator.testId("M-DIARY-01.rating.stars-3-5")
            .web(Locator.css("[role='dialog'] select option[value='3.5']"));

    public static final Locator REWATCH =
            Locator.testId("M-DIARY-01.rewatch").web(Locator.css("[role='dialog'] input[type='checkbox']"));

    /** App only: the web writes the review from the diary entry afterwards. */
    public static final Locator REVIEW = Locator.testId("M-DIARY-01.review");

    /** App only: "Contains spoilers" for the review. */
    public static final Locator SPOILER = Locator.testId("M-DIARY-01.spoiler");

    public static final Locator SAVE =
            Locator.testId("M-DIARY-01.save").web(Locator.css("[role='dialog'] button[type='submit']"));

    public static final Locator CLOSE = Locator.testId("M-DIARY-01.close")
            .web(Locator.xpath(DIALOG + "//button[normalize-space()='Cancel']"));

    /**
     * Web only: why the log was not saved ("Choose the film you watched.", the API's reason).
     * TODO(locator): the app's error line above the form has no test id (proposed
     * {@code M-DIARY-01.error}).
     */
    public static final Locator ERROR = Locator.css("[role='dialog'] [role='alert']");
}
