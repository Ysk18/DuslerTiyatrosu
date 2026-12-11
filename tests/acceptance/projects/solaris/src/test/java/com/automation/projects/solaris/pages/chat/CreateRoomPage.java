package com.automation.projects.solaris.pages.chat;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** New room (mobile M-CHAT-04, web W-CHAT-01; FR-11.1). Public rooms need the blue tick (FR-03.6). */
public class CreateRoomPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-CHAT-04").web(Locator.testId("W-CHAT-01"));

    public static final Locator NAME = Locator.testId("M-CHAT-04.name").web(Locator.testId("W-CHAT-01.name"));

    public static final Locator DESCRIPTION =
            Locator.testId("M-CHAT-04.description").web(Locator.testId("W-CHAT-01.description"));

    /** "Private · only with an invite code", the default. */
    public static final Locator PRIVATE = Locator.testId("M-CHAT-04.private").web(Locator.testId("W-CHAT-01.private"));

    public static final Locator PUBLIC = Locator.testId("M-CHAT-04.public").web(Locator.testId("W-CHAT-01.public"));

    public static final Locator CREATE = Locator.testId("M-CHAT-04.create").web(Locator.testId("W-CHAT-01.create"));

    /** Web only: why the room was not created, such as "Only verified accounts can create public rooms." */
    public static final Locator ERROR = Locator.testId("W-CHAT-01.error");
}
