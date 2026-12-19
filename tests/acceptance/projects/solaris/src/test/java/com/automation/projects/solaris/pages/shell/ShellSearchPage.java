package com.automation.projects.solaris.pages.shell;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Search results (W-SEARCH-02, catalog's SearchScreen.tsx at {@code /search}), only as far as the
 * shell scenarios need it: that the right page loaded.
 */
public class ShellSearchPage {

    /** The results page, with or without a query. */
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-SEARCH-02");
}
