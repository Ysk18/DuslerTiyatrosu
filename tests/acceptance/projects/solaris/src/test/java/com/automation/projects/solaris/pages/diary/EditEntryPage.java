package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Edit a diary entry's watch date, rating and rewatch mark (FR-08.4): the app's M-DIARY-03 edit
 * sheet and the web's "Edit entry" dialog of the diary ({@code W-DIARY-03.edit-dialog}).
 */
public class EditEntryPage {

    private static final String WEB = "W-DIARY-03.edit-dialog";

    /** App: the sheet's Save, because the page that shows an entry to read is M-DIARY-03 too. */
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-DIARY-03.save").web(Locator.testId(WEB));

    public static final Locator DATE = Locator.testId("M-DIARY-03.date").web(Locator.testId(WEB + ".date"));

    /** The 4-star target of the rating stars (RatingInput: `<id>.stars-4` on the web). */
    public static final Locator RATING_4 =
            Locator.testId("M-DIARY-03.rating.star-4").web(Locator.testId(WEB + ".rating.stars-4"));

    public static final Locator RATING_3_5 =
            Locator.testId("M-DIARY-03.rating.star-4")// App: tapping the chosen 4th star again makes it half; web: the 4th star's left half.
            .web(Locator.testId(WEB + ".rating.stars-3-5"));

    /** Remove the entry's rating: the app's "clear" button, the web's "Not rated" choice. */
    public static final Locator NO_RATING =
            Locator.testId("M-DIARY-03.rating.clear").web(Locator.testId(WEB + ".rating.clear"));

    public static final Locator REWATCH = Locator.testId("M-DIARY-03.rewatch").web(Locator.testId(WEB + ".rewatch"));

    public static final Locator SAVE = Locator.testId("M-DIARY-03.save").web(Locator.testId(WEB + ".save"));

    /** Web: "Cancel". */
    public static final Locator CLOSE = Locator.testId("M-DIARY-03.close").web(Locator.testId(WEB + ".close"));
}
