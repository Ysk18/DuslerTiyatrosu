package com.automation.projects.solaris.pages.moderation;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Blocked domains (W-MOD-07, FR-15.3, FR-15.9), web only, for Moderators and Admins. A domain
 * just added is first on the list, so REMOVE matches it.
 */
public class BlockedDomainsPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-MOD-07");

    public static final Locator DOMAIN = Locator.testId("W-MOD-07.domain");
    public static final Locator ADD = Locator.testId("W-MOD-07.add");
    /** "Enter a domain like example.com, without https:// or a path." */
    public static final Locator ERROR = Locator.testId("W-MOD-07.error");
    /** "… is blocked. New content with links to it is refused." / "… is allowed again …" */
    public static final Locator STATUS = Locator.testId("W-MOD-07.status");

    /** The seeded blocked domain (db/seed/080_moderation_demo_lists.sql). */
    public static final Locator SEEDED_DOMAIN = Locator.testId("W-MOD-07.entry-tix-free.example");
    /** Remove on the first domain of the list (the newest). */
    public static final Locator REMOVE = Locator.testId("W-MOD-07.remove");

    public static final Locator REMOVE_DIALOG = Locator.testId("W-MOD-07.remove-dialog");
    public static final Locator REMOVE_CONFIRM = Locator.testId("W-MOD-07.remove-dialog.confirm");
}
