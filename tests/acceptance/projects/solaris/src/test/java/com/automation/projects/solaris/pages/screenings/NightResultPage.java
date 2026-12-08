package com.automation.projects.solaris.pages.screenings;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * A decided Movie Night (M-NIGHT-05, W-NIGHT-05, FR-13.8, FR-13.9): the winner, the countdown and
 * where to watch it; or, when nobody said yes, the creator's pick.
 */
public class NightResultPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-NIGHT-05").web(Locator.testId("W-NIGHT-05"));

    /** Web only: the countdown to the start. */
    public static final Locator COUNTDOWN = Locator.testId("W-NIGHT-05.countdown");
    /** Web: the where-to-watch section; app: the first platform button. */
    public static final Locator WHERE_TO_WATCH = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-NIGHT-05.platform-.+\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-NIGHT-05.platform-'"))
            .web(Locator.testId("W-NIGHT-05.where-to-watch"));

    /** The creator's pick when nobody said yes (V5). */
    public static final Locator FIRST_PICK = Locator.androidUiAutomator(
                    "new UiSelector().resourceIdMatches(\"M-NIGHT-05.pick-[0-9]+\")")
            .ios(Locator.iosPredicate("name BEGINSWITH 'M-NIGHT-05.pick-' AND name != 'M-NIGHT-05.pick-confirm'"))
            .web(Locator.css("[data-testid^=\"W-NIGHT-05.pick-\"]:not([data-testid=\"W-NIGHT-05.pick-confirm\"])"));
    public static final Locator PICK_CONFIRM =
            Locator.testId("M-NIGHT-05.pick-confirm").web(Locator.testId("W-NIGHT-05.pick-confirm"));
}
