package com.automation.projects.solaris.pages.moderation;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Moderation settings (W-MOD-08, FR-15.2), web only: flag-only mode. Moderators see it, only Admins
 * change it; the banner (C-BANNER) shows on every moderation page while it is on.
 */
public class ModerationSettingsPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-MOD-08");

    /** The flag-only switch (aria-disabled for a Moderator). */
    public static final Locator SWITCH = Locator.testId("W-MOD-08.switch");
    /** The line under the switch: off, on since …, or "Only Admins can change this." */
    public static final Locator STATE = Locator.testId("W-MOD-08.state");
    public static final Locator READ_ONLY =
            Locator.css("[data-testid=\"W-MOD-08.switch\"][aria-disabled=\"true\"]");
    public static final Locator SWITCH_ON =
            Locator.css("[data-testid=\"W-MOD-08.switch\"][aria-checked=\"true\"]");

    public static final Locator TURN_ON_DIALOG = Locator.testId("W-MOD-08.turn-on-dialog");
    public static final Locator TURN_ON = Locator.testId("W-MOD-08.turn-on-dialog.confirm");
    public static final Locator TURN_ON_CANCEL = Locator.testId("W-MOD-08.turn-on-dialog.cancel");

    public static final Locator BANNER = Locator.testId("C-BANNER.flag-only");
    /** Admins only: turns flag-only mode off from the banner. */
    public static final Locator BANNER_TURN_OFF = Locator.testId("C-BANNER.flag-only.turn-off");
}
