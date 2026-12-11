package com.automation.projects.solaris.pages.chat;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Join a private room with an invite code (mobile M-CHAT-06, web W-CHAT-03; FR-11.3). */
public class JoinWithCodePage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-CHAT-06").web(Locator.testId("W-CHAT-03"));

    public static final Locator CODE = Locator.testId("M-CHAT-06.code").web(Locator.testId("W-CHAT-03.code"));

    public static final Locator JOIN = Locator.testId("M-CHAT-06.join").web(Locator.testId("W-CHAT-03.join"));

    /** Web only: a wrong, expired or used-up code. */
    public static final Locator ERROR = Locator.testId("W-CHAT-03.error");
}
