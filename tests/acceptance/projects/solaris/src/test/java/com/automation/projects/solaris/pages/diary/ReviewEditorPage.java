package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Write, change or delete the review of a diary entry, at most 5000 characters, optionally marked
 * as a spoiler (FR-08.3, FR-08.4): the app's M-DIARY-02 screen and the web's W-DIARY-02 dialog
 * ("Review of &lt;title&gt;"). Both use the same ids after the design ID.
 */
public class ReviewEditorPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-DIARY-02").web(Locator.testId("W-DIARY-02"));

    public static final Locator TEXT = Locator.testId("M-DIARY-02.text").web(Locator.testId("W-DIARY-02.text"));

    /** "Contains spoilers". */
    public static final Locator SPOILER =
            Locator.testId("M-DIARY-02.spoiler").web(Locator.testId("W-DIARY-02.spoiler"));

    public static final Locator SAVE = Locator.testId("M-DIARY-02.save").web(Locator.testId("W-DIARY-02.save"));

    /** "Delete review": only when the entry already has a review. */
    public static final Locator DELETE = Locator.testId("M-DIARY-02.delete").web(Locator.testId("W-DIARY-02.delete"));

    /** "Delete" in "Delete this review?", asked after "Delete review" (UI-074). */
    public static final Locator CONFIRM_DELETE = Locator.testId("M-DIARY-02.delete-dialog.confirm")
            .web(Locator.testId("W-DIARY-02.delete-dialog.confirm"));

    /** Web: "Cancel". */
    public static final Locator CLOSE = Locator.testId("M-DIARY-02.close").web(Locator.testId("W-DIARY-02.close"));
}
