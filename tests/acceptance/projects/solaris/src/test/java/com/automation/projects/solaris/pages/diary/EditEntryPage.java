package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Edit a diary entry's watch date, rating and rewatch mark (FR-08.4): the app's M-DIARY-03 screen
 * and the web's "Edit entry" dialog of the diary.
 *
 * <p>TODO(locator): the web dialog has no test ids (proposed {@code W-DIARY-03.edit-dialog.*}).
 */
public class EditEntryPage {

    private static final String DIALOG = "//div[@role='dialog'][.//h2[normalize-space()='Edit entry']]";

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-DIARY-03").web(Locator.xpath(DIALOG));

    public static final Locator DATE =
            Locator.testId("M-DIARY-03.date").web(Locator.css("[role='dialog'] input[type='date']"));

    public static final Locator RATING_4 = Locator.testId("M-DIARY-03.rating.stars-4")
            .web(Locator.css("[role='dialog'] select option[value='4']"));

    public static final Locator RATING_3_5 = Locator.testId("M-DIARY-03.rating.stars-3-5")
            .web(Locator.css("[role='dialog'] select option[value='3.5']"));

    /** Remove the entry's rating: the app's "clear" button, the web's "Not rated" choice. */
    public static final Locator NO_RATING = Locator.testId("M-DIARY-03.rating.clear")
            .web(Locator.css("[role='dialog'] select option[value='']"));

    public static final Locator REWATCH =
            Locator.testId("M-DIARY-03.rewatch").web(Locator.css("[role='dialog'] input[type='checkbox']"));

    public static final Locator SAVE =
            Locator.testId("M-DIARY-03.save").web(Locator.css("[role='dialog'] button[type='submit']"));

    public static final Locator CLOSE = Locator.testId("M-DIARY-03.close")
            .web(Locator.xpath(DIALOG + "//button[normalize-space()='Cancel']"));
}
