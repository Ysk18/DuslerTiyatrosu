package com.automation.projects.solaris.pages.screenings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Swipe voting (M-NIGHT-04, FR-13.5), app only: one candidate card at a time with No and Yes
 * buttons (the same as swiping left and right). The web votes on the night page itself.
 */
public class SwipeVotingPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-NIGHT-04");

    public static final Locator CARD = Locator.testId("M-NIGHT-04.card");
    public static final Locator NO = Locator.testId("M-NIGHT-04.card.no");
    public static final Locator YES = Locator.testId("M-NIGHT-04.card.yes");
    public static final Locator BACK = Locator.testId("M-NIGHT-04.back");
}
