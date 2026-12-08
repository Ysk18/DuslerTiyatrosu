package com.automation.projects.solaris.pages.screenings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * New Movie Night (M-NIGHT-02, W-NIGHT-03, FR-13.1): a title, the start and the voting deadline.
 * In the app the two times are pickers with valid defaults; on the web they are date-time fields.
 */
public class CreateMovieNightPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-NIGHT-02").web(Locator.testId("W-NIGHT-03"));

    public static final Locator TITLE = Locator.testId("M-NIGHT-02.title").web(Locator.testId("W-NIGHT-03.title"));
    public static final Locator STARTS = Locator.testId("M-NIGHT-02.starts").web(Locator.testId("W-NIGHT-03.starts"));
    public static final Locator DEADLINE =
            Locator.testId("M-NIGHT-02.deadline").web(Locator.testId("W-NIGHT-03.deadline"));
    public static final Locator CREATE = Locator.testId("M-NIGHT-02.create").web(Locator.testId("W-NIGHT-03.create"));
}
