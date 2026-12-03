package com.automation.projects.solaris.pages.safety;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Blocked users (mobile M-SAFETY-03). Rows are `M-SAFETY-03.row.<username, _ as ->`. */
public class BlockedUsersPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SAFETY-03");

    /** "No one blocked" (M-SAFETY-03.empty). */
    public static final Locator EMPTY = Locator.testId("M-SAFETY-03.empty");
}
