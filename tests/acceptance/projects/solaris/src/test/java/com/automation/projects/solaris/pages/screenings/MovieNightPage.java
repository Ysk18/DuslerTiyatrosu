package com.automation.projects.solaris.pages.screenings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * A Movie Night while it is voting (M-NIGHT-03, W-NIGHT-04, FR-13.2–FR-13.6): the candidates,
 * joining and leaving, and the creator's change-time and cancel. On the web each candidate has its
 * own Yes / No; in the app Vote opens swipe voting (SwipeVotingPage). Candidates carry the film id
 * in the test id, so the candidate keys match the first.
 */
public class MovieNightPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-NIGHT-03").web(Locator.testId("W-NIGHT-04"));

    public static final Locator FIRST_CANDIDATE = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-NIGHT-03.candidate-.+\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-NIGHT-03.candidate-'"))
            .web(Locator.css("[data-testid^=\"W-NIGHT-04.candidate-\"]:not([data-testid$=\".yes\"]):not([data-testid$=\".no\"])"));
    /** Web only: Yes on the first candidate. */
    public static final Locator FIRST_YES =
            Locator.css("[data-testid^=\"W-NIGHT-04.candidate-\"][data-testid$=\".yes\"]");
    /** Web only: No on the first candidate. */
    public static final Locator FIRST_NO =
            Locator.css("[data-testid^=\"W-NIGHT-04.candidate-\"][data-testid$=\".no\"]");
    /** App only: opens swipe voting (M-NIGHT-04). */
    public static final Locator VOTE = Locator.testId("M-NIGHT-03.vote");
    public static final Locator ADD_FILM =
            Locator.testId("M-NIGHT-03.add-film").web(Locator.testId("W-NIGHT-04.add-film"));

    public static final Locator JOIN = Locator.testId("M-NIGHT-03.join").web(Locator.testId("W-NIGHT-04.join"));
    public static final Locator LEAVE = Locator.testId("M-NIGHT-03.leave").web(Locator.testId("W-NIGHT-04.leave"));
    public static final Locator LEAVE_CONFIRM = Locator.testId("M-NIGHT-03.leave-dialog.confirm")
            .web(Locator.testId("W-NIGHT-04.leave-dialog.confirm"));

    public static final Locator CANCEL = Locator.testId("M-NIGHT-03.cancel").web(Locator.testId("W-NIGHT-04.cancel"));
    public static final Locator CANCEL_CONFIRM = Locator.testId("M-NIGHT-03.cancel-dialog.confirm")
            .web(Locator.testId("W-NIGHT-04.cancel-dialog.confirm"));
    /** Web: the cancelled notice on a cancelled night. */
    public static final Locator CANCELLED = Locator.testId("W-NIGHT-04.cancelled");
}
