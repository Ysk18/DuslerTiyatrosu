package com.automation.projects.solaris.pages.chat;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * An open room with its timeline and composer: M-CHAT-10 in the app, the right pane of the Rooms page
 * (W-CHAT-07) on the web. Messages carry their id in the test id ({@code M-CHAT-10.message.<id>},
 * {@code W-CHAT-07.message-<id>}); a spoiler adds {@code .show-spoiler} until it is shown, then {@code .text}
 * (FR-11.11).
 */
public class RoomPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-CHAT-10").web(Locator.testId("W-CHAT-07"));

    /** Mobile only: the app bar's back arrow (Flutter's BackButton, whose tooltip is "Back"). */
    public static final Locator BACK = Locator.accessibilityId("Back");

    public static final Locator COMPOSER =
            Locator.testId("M-CHAT-10.composer").web(Locator.testId("W-CHAT-07.composer"));

    public static final Locator SEND = Locator.testId("M-CHAT-10.send").web(Locator.testId("W-CHAT-07.send"));

    /** Tags the next message as a spoiler. */
    public static final Locator SPOILER = Locator.testId("M-CHAT-10.spoiler").web(Locator.testId("W-CHAT-07.spoiler"));

    /**
     * deniz's spoiler about Inception, veiled (db/seed/092_chat_demo_acceptance_messages.sql): "Show spoiler" on
     * the web, the veil itself in the app.
     */
    public static final Locator SHOW_SPOILER =
            Locator.testId("M-CHAT-10.message.01900000-0000-7000-8000-00000000d103.show-spoiler")
                    .web(Locator.testId("W-CHAT-07.message-01900000-0000-7000-8000-00000000d103.show-spoiler"));

    /** The same spoiler's text, once shown. */
    public static final Locator SPOILER_TEXT =
            Locator.testId("M-CHAT-10.message.01900000-0000-7000-8000-00000000d103.text")
                    .web(Locator.testId("W-CHAT-07.message-01900000-0000-7000-8000-00000000d103.text"));

    /** Web only: the room's second message, the spoiler the scenario sends, still veiled. */
    public static final Locator SECOND_MESSAGE_VEILED = Locator.css(
            "[data-testid=\"W-CHAT-07.messages\"] > li[data-testid^=\"W-CHAT-07.message-\"]:nth-of-type(2)"
                    + " [data-testid$=\".show-spoiler\"]");

    /**
     * Web only: "Mark as spoiler" on deniz's first message in Acceptance Spoiler Room, shown to the owner and
     * room moderators (FR-11.17; db/seed/092_chat_demo_acceptance_messages.sql).
     */
    public static final Locator MARK_SPOILER = Locator.css(
            "[data-testid=\"W-CHAT-07.message-01900000-0000-7000-8000-00000000d104\"] [data-testid=\"W-CHAT-07.mark-spoiler\"]");

    /**
     * A message a room moderator marked, veiled as "Marked as spoiler": on the web the one the scenario marks, in
     * the app the one the seed marked already.
     */
    public static final Locator MARKED_SPOILER =
            Locator.testId("M-CHAT-10.message.01900000-0000-7000-8000-00000000d105.show-spoiler")
                    .web(Locator.testId("W-CHAT-07.message-01900000-0000-7000-8000-00000000d104.show-spoiler"));

    /** The same message's text, once shown. */
    public static final Locator MARKED_TEXT =
            Locator.testId("M-CHAT-10.message.01900000-0000-7000-8000-00000000d105.text")
                    .web(Locator.testId("W-CHAT-07.message-01900000-0000-7000-8000-00000000d104.text"));
}
