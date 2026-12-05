package com.automation.projects.solaris.pages.safety;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * "Block @name?" (mobile bottom sheet M-SAFETY-01 from #147, web dialog W-SAFETY-02; FR-02.6). Opened from
 * the ⋯ menu of a user's cinema or content.
 */
public class BlockSheet {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SAFETY-01").web(Locator.testId("W-SAFETY-02"));

    public static final Locator BLOCK = Locator.testId("M-SAFETY-01.block").web(Locator.testId("W-SAFETY-02.block"));

    public static final Locator CANCEL = Locator.testId("M-SAFETY-01.cancel").web(Locator.testId("W-SAFETY-02.cancel"));
}
