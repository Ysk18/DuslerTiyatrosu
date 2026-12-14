package com.automation.projects.solaris.pages.catalog;

import com.automation.core.pages.Locator;

/**
 * App only: the Search tab of the bottom navigation (C-BOTTOM-NAV), written as {@code CatalogNav.SEARCH_TAB}
 * from any screen. Kept with the catalog pages so it does not clash with the navigation pages of other areas.
 */
public class CatalogNav {

    public static final Locator SEARCH_TAB = Locator.testId("C-BOTTOM-NAV.search");
}
