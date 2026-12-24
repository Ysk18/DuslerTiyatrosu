package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Log a film (mobile M-DIARY-01, a sheet over the page; web W-DIARY-01, the "Log a film" dialog): find the
 * film, then the watch date (today by default, never later), an optional half-star rating, the
 * rewatch mark and, in the app only, an optional review (FR-08.1, FR-08.2, FR-08.3). Opened from a
 * film's page the film is already chosen. The web dialog uses the app's ids after its design ID.
 */
public class LogFilmPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-DIARY-01").web(Locator.testId("W-DIARY-01"));

    /** The film search; hidden once a film is chosen. */
    public static final Locator FILM_SEARCH =
            Locator.testId("M-DIARY-01.search").web(Locator.testId("W-DIARY-01.search"));

    /** The first search result (ids are {@code M-DIARY-01.result-<film id>}, {@code W-DIARY-01.result-<film id>}). */
    public static final Locator FIRST_RESULT = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-DIARY-01.result-[0-9]+\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-DIARY-01.result-'"))
            .web(Locator.css("[data-testid^='W-DIARY-01.result-']"));

    /** Web only: the diary scenarios' film ({@code diary.film.title} = Arrival) as the chosen film. */
    public static final Locator DIARY_FILM =
            Locator.xpath("//*[@data-testid='W-DIARY-01']//span[normalize-space()='Arrival']");

    /** "Change" next to the chosen film (not shown when the log was opened from the film's page). */
    public static final Locator CHANGE_FILM =
            Locator.testId("M-DIARY-01.change-film").web(Locator.testId("W-DIARY-01.change-film"));

    /** The watch date: today by default; the app's date picker and the web field stop at today. */
    public static final Locator DATE = Locator.testId("M-DIARY-01.date").web(Locator.testId("W-DIARY-01.date"));

    /** The rating: the app's stars, the web's "Rating" list. */
    public static final Locator RATING =
            Locator.testId("M-DIARY-01.rating.star-5").web(Locator.testId("W-DIARY-01.rating"));

    /** The 4-star target of the rating stars (RatingInput: `<id>.stars-4` on the web). */
    public static final Locator RATING_4 =
            Locator.testId("M-DIARY-01.rating.star-4").web(Locator.testId("W-DIARY-01.rating.stars-4"));

    public static final Locator RATING_3_5 =
            Locator.testId("M-DIARY-01.rating.star-4")// App: tapping the chosen 4th star again makes it half; web: the 4th star's left half.
            .web(Locator.testId("W-DIARY-01.rating.stars-3-5"));

    public static final Locator REWATCH = Locator.testId("M-DIARY-01.rewatch").web(Locator.testId("W-DIARY-01.rewatch"));

    /**
     * App only: "Add a review" opens the review editor ({@link ReviewEditorPage}); its Save comes back
     * here, and the review is sent with the log. The web writes it from the diary entry afterwards.
     */
    public static final Locator ADD_REVIEW = Locator.testId("M-DIARY-01.add-review");

    public static final Locator SAVE = Locator.testId("M-DIARY-01.save").web(Locator.testId("W-DIARY-01.save"));

    /** Web: "Cancel". */
    public static final Locator CLOSE = Locator.testId("M-DIARY-01.close").web(Locator.testId("W-DIARY-01.close"));

    /** Why the log was not saved ("Choose the film you watched.", the API's reason). */
    public static final Locator ERROR = Locator.testId("M-DIARY-01.error").web(Locator.testId("W-DIARY-01.error"));
}
