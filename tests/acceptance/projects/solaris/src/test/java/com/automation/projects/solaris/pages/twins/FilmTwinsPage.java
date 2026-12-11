package com.automation.projects.solaris.pages.twins;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Film twins (mobile M-TWINS-02, web W-TWINS-02, FR-09.2–FR-09.4): the Twins, Requests and Matches
 * tabs. The relation button (C-RELATION-BUTTON) and its confirmations open over this page; with
 * several twins on the list, an element key matches the first one.
 */
public class FilmTwinsPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-TWINS-02").web(Locator.testId("W-TWINS-02"));

    public static final Locator TWINS_TAB =
            Locator.testId("M-TWINS-02.tab.twins").web(Locator.testId("W-TWINS-02.tab.twins"));
    public static final Locator REQUESTS_TAB =
            Locator.testId("M-TWINS-02.tab.requests").web(Locator.testId("W-TWINS-02.tab.requests"));
    public static final Locator MATCHES_TAB =
            Locator.testId("M-TWINS-02.tab.matches").web(Locator.testId("W-TWINS-02.tab.matches"));

    /** A twin on the list (the first one); tapping it opens the twin's detail. */
    public static final Locator TWIN = Locator.testId("M-TWINS-02.twin").web(Locator.testId("W-TWINS-02.twin"));
    /** "Rate N more films to find your film twins" (FR-09.2's minimum of ratings). */
    public static final Locator NOT_ENOUGH_RATINGS = Locator.testId("M-TWINS-02.not-enough-ratings")
            .web(Locator.testId("W-TWINS-02.not-enough-ratings"));
    /** No match requests (the app: none received or sent; the web: none received). */
    public static final Locator NO_REQUESTS =
            Locator.testId("M-TWINS-02.no-requests").web(Locator.testId("W-TWINS-02.no-requests"));

    // The relation button (C-RELATION-BUTTON), the same ids on web and app.
    public static final Locator SEND_REQUEST = Locator.testId("C-RELATION-BUTTON.send");
    /** "Request sent": tapping it asks whether to withdraw the request. */
    public static final Locator WITHDRAW = Locator.testId("C-RELATION-BUTTON.withdraw");
    public static final Locator ACCEPT = Locator.testId("C-RELATION-BUTTON.accept");
    public static final Locator DECLINE = Locator.testId("C-RELATION-BUTTON.decline");
    /** A match: "Message" opens the private conversation (FR-11.12). */
    public static final Locator MESSAGE = Locator.testId("C-RELATION-BUTTON.message");
    /** Web only: what went wrong under the button. */
    public static final Locator RELATION_ERROR = Locator.testId("C-RELATION-BUTTON.error");

    /** "Withdraw your request?" (M-TWINS-02.withdraw-confirmation; a sheet in the app, a dialog on the web). */
    public static final Locator WITHDRAW_CONFIRMATION = Locator.testId("M-TWINS-02.withdraw-confirmation")
            .web(Locator.testId("W-TWINS-02.withdraw-confirmation"));
    public static final Locator WITHDRAW_CONFIRM = Locator.testId("M-TWINS-02.withdraw-confirmation.confirm")
            .web(Locator.testId("W-TWINS-02.withdraw-confirmation.confirm"));
    public static final Locator WITHDRAW_KEEP = Locator.testId("M-TWINS-02.withdraw-confirmation.keep")
            .web(Locator.testId("W-TWINS-02.withdraw-confirmation.keep"));
}
