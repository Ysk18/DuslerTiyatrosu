package com.automation.projects.solaris.pages.twins;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * A twin's detail (mobile M-TWINS-01, a sheet over the list; web W-TWINS-01, a panel next to it at
 * /twins/{id}): match %, shared favorites and the films they loved that the viewer hasn't seen
 * (FR-09.3).
 */
public class TwinDetailPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-TWINS-01").web(Locator.testId("W-TWINS-01"));
}
