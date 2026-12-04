package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Write, change or delete the review of a diary entry, at most 5000 characters, optionally marked
 * as a spoiler (FR-08.3, FR-08.4): the app's M-DIARY-02 screen and the web's W-DIARY-02 dialog
 * ("Review of &lt;title&gt;").
 *
 * <p>TODO(locator): the web dialog has no test ids (proposed {@code W-DIARY-02}, {@code .text},
 * {@code .spoiler}, {@code .save}, {@code .delete}).
 */
public class ReviewEditorPage {

    private static final String DIALOG = "//div[@role='dialog'][.//h2[starts-with(normalize-space(),'Review of ')]]";

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-DIARY-02").web(Locator.xpath(DIALOG));

    public static final Locator TEXT = Locator.testId("M-DIARY-02.text").web(Locator.css("[role='dialog'] textarea"));

    /** "Contains spoilers". */
    public static final Locator SPOILER =
            Locator.testId("M-DIARY-02.spoiler").web(Locator.css("[role='dialog'] input[type='checkbox']"));

    public static final Locator SAVE =
            Locator.testId("M-DIARY-02.save").web(Locator.css("[role='dialog'] button[type='submit']"));

    /** "Delete review": only when the entry already has a review. */
    public static final Locator DELETE = Locator.testId("M-DIARY-02.delete")
            .web(Locator.xpath(DIALOG + "//button[normalize-space()='Delete review']"));

    public static final Locator CLOSE = Locator.testId("M-DIARY-02.close")
            .web(Locator.xpath(DIALOG + "//button[normalize-space()='Cancel']"));
}
