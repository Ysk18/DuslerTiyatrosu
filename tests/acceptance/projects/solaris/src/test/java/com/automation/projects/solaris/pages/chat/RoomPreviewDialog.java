package com.automation.projects.solaris.pages.chat;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** A public room before joining it (W-CHAT-08, web dialog over Discover; FR-11.4). */
public class RoomPreviewDialog {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-CHAT-08");

    public static final Locator JOIN = Locator.testId("W-CHAT-08.join");

    public static final Locator CANCEL = Locator.testId("W-CHAT-08.cancel");

    /** Why joining failed, such as a full room. */
    public static final Locator ERROR = Locator.testId("W-CHAT-08.error");
}
