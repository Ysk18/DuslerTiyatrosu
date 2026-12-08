package com.automation.projects.solaris.pages.moderation;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The moderation queue (W-MOD-01, FR-15.5, FR-15.6), web only, for Moderators and Admins. Items
 * carry their id in the test id, so the item keys match the first (oldest) item.
 */
public class ModerationQueuePage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-MOD-01");

    public static final Locator KIND = Locator.testId("W-MOD-01.kind");
    /** The oldest open item. */
    public static final Locator FIRST_ITEM = Locator.css("[data-testid^=\"W-MOD-01.item-\"]");
    /** Open on the oldest item: shows its panel. */
    public static final Locator OPEN_FIRST = Locator.css("[data-testid^=\"W-MOD-01.open-\"]");

    // The item panel (W-MOD-01 detail).
    public static final Locator PANEL = Locator.testId("W-MOD-01.panel");
    public static final Locator DISMISS = Locator.testId("W-MOD-01.dismiss");
    public static final Locator REMOVE = Locator.testId("W-MOD-01.remove");
    public static final Locator SUSPEND_AUTHOR = Locator.testId("W-MOD-01.suspend-author");
    /** "Dismissed. The … stays." or "… removed. The author was told." */
    public static final Locator STATUS = Locator.testId("W-MOD-01.status");

    /** The flag-only banner (C-BANNER) across every moderation page while the mode is on. */
    public static final Locator FLAG_ONLY_BANNER = Locator.testId("C-BANNER.flag-only");
}
