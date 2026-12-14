package com.automation.projects.solaris.pages.moderation;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The word lists (W-MOD-06, FR-15.1, FR-15.9), web only, for Moderators and Admins: the Turkish
 * and English tabs, adding a word or phrase as Flag or Block, and removing one. Entries carry
 * their id in the test id; REMOVE matches the first entry shown (search narrows the list).
 */
public class WordListsPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-MOD-06");

    public static final Locator TURKISH_TAB = Locator.testId("W-MOD-06.tab-tr");
    public static final Locator ENGLISH_TAB = Locator.testId("W-MOD-06.tab-en");

    public static final Locator WORD = Locator.testId("W-MOD-06.word");
    public static final Locator FLAG = Locator.testId("W-MOD-06.action-flag");
    public static final Locator BLOCK = Locator.testId("W-MOD-06.action-block");
    public static final Locator ADD = Locator.testId("W-MOD-06.add");
    /** Under the field: "Type a word or phrase." or the server's "… is already on the … list". */
    public static final Locator ERROR = Locator.testId("W-MOD-06.error");
    /** The entry already on the list, highlighted after a duplicate, or the one just added. */
    public static final Locator HIGHLIGHTED_ENTRY =
            Locator.css("[data-testid^=\"W-MOD-06.entry-\"][aria-current=\"true\"]");
    /** "“…” added to the … list as …", "“…” removed from the … list." */
    public static final Locator STATUS = Locator.testId("W-MOD-06.status");

    public static final Locator SEARCH = Locator.testId("W-MOD-06.search");
    public static final Locator COUNT = Locator.testId("W-MOD-06.count");
    /** The first entry shown. */
    public static final Locator FIRST_ENTRY = Locator.css("[data-testid^=\"W-MOD-06.entry-\"]");
    /** Remove on the first entry shown. */
    public static final Locator REMOVE = Locator.testId("W-MOD-06.remove");

    public static final Locator REMOVE_DIALOG = Locator.testId("W-MOD-06.remove-dialog");
    public static final Locator REMOVE_CONFIRM = Locator.testId("W-MOD-06.remove-dialog.confirm");
    public static final Locator REMOVE_CANCEL = Locator.testId("W-MOD-06.remove-dialog.cancel");
}
