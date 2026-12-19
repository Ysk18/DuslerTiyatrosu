package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Edit a diary entry's watch date, rating and rewatch mark (FR-08.4): the app's M-DIARY-03 screen
 * and the web's "Edit entry" dialog of the diary ({@code W-DIARY-03.edit-dialog}).
 */
public class EditEntryPage {

    private static final String WEB = "W-DIARY-03.edit-dialog";

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-DIARY-03").web(Locator.testId(WEB));

    public static final Locator DATE = Locator.testId("M-DIARY-03.date").web(Locator.testId(WEB + ".date"));

    /** Web: the choice of the "Rating" list, with the app's id. */
    public static final Locator RATING_4 =
            Locator.testId("M-DIARY-03.rating.star-4").web(Locator.css("[data-testid='" + WEB + ".rating'] button[aria-label='4 stars']"));

    public static final Locator RATING_3_5 =
            Locator.testId("M-DIARY-03.rating.star-4")// Tapping the chosen 4th star again makes it half (foundation RatingInput), in the app too.
            .web(Locator.css("[data-testid='" + WEB + ".rating'] button[aria-label='4 stars']"));

    /** Remove the entry's rating: the app's "clear" button, the web's "Not rated" choice. */
    public static final Locator NO_RATING =
            Locator.testId("M-DIARY-03.rating.clear").web(Locator.testId(WEB + ".rating.clear"));

    public static final Locator REWATCH = Locator.testId("M-DIARY-03.rewatch").web(Locator.testId(WEB + ".rewatch"));

    public static final Locator SAVE = Locator.testId("M-DIARY-03.save").web(Locator.testId(WEB + ".save"));

    /** Web: "Cancel". */
    public static final Locator CLOSE = Locator.testId("M-DIARY-03.close").web(Locator.testId(WEB + ".close"));
}
