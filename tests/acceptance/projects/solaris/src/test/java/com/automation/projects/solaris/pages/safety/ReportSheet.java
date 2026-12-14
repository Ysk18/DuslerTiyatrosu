package com.automation.projects.solaris.pages.safety;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Report a user or content with a reason and an optional comment (mobile bottom sheet M-SAFETY-02 from
 * #147, web dialog W-SAFETY-03; FR-02.8). After sending, the same sheet says "Thanks for reporting".
 */
public class ReportSheet {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SAFETY-02").web(Locator.testId("W-SAFETY-03"));

    public static final Locator REASON_SPAM =
            Locator.testId("M-SAFETY-02.reason.spam").web(Locator.testId("W-SAFETY-03.reason-spam"));

    public static final Locator REASON_OTHER =
            Locator.testId("M-SAFETY-02.reason.other").web(Locator.testId("W-SAFETY-03.reason-other"));

    public static final Locator COMMENT = Locator.testId("M-SAFETY-02.comment").web(Locator.testId("W-SAFETY-03.comment"));

    public static final Locator SEND = Locator.testId("M-SAFETY-02.send").web(Locator.testId("W-SAFETY-03.send"));

    /** The confirmation: "Thanks for reporting". */
    public static final Locator THANKS = Locator.testId("M-SAFETY-02.thanks").web(Locator.testId("W-SAFETY-03.thanks"));

    /** On the confirmation: "Also block @name" (for a user or what a user wrote). */
    public static final Locator ALSO_BLOCK =
            Locator.testId("M-SAFETY-02.also-block").web(Locator.testId("W-SAFETY-03.also-block"));

    public static final Locator DONE = Locator.testId("M-SAFETY-02.done").web(Locator.testId("W-SAFETY-03.done"));
}
