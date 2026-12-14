package com.automation.projects.solaris.pages.shell;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Search results (W-SEARCH-02, catalog's SearchPage.tsx at {@code /search}), only as far as the
 * shell scenarios need it: that the right page loaded.
 */
public class ShellSearchPage {

    /** The filter panel, shown on the results page with or without a query. */
    // TODO(locator): SearchPage.tsx has no test ids; ask for data-testid="W-SEARCH-02" on its root.
    @PageAnchor
    public static final Locator SCREEN = Locator.css("main#content section[aria-labelledby='filters-heading']");
}
