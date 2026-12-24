package com.automation.projects.solaris.pages.home;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Home, the lobby of Solaris (web W-HOME-01, mobile M-HOME-01). */
public class HomePage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-HOME-01").web(Locator.testId("W-HOME-01"));

    /** Mobile only: the Profile tab of the bottom navigation (C-BOTTOM-NAV). */
    public static final Locator PROFILE_TAB = Locator.testId("C-BOTTOM-NAV.profile");
    /** Mobile only: the Rooms tab of the bottom navigation (M-CHAT-01; the web has /rooms). */
    public static final Locator ROOMS_TAB = Locator.testId("C-BOTTOM-NAV.rooms");
    /**
     * The For you shelf (FR-10.1): "For you" with enough ratings, else "Popular on Solaris" with
     * the hint below. Shown only when it has films.
     */
    public static final Locator FOR_YOU = Locator.testId("M-HOME-01.for-you").web(Locator.testId("W-HOME-01.for-you"));
    /**
     * "Rate N more films and this becomes For you." on the popular shelf. On the web not for a new
     * account, whose welcome says it ({@link #WELCOME_RATE_FILMS}).
     */
    public static final Locator FOR_YOU_HINT =
            Locator.testId("M-HOME-01.for-you.hint").web(Locator.testId("W-HOME-01.for-you.hint"));
    /** Web only: "Rate films" in the first step, "Rate 10 films", of a new account's welcome (FR-10.4). */
    public static final Locator WELCOME_RATE_FILMS = Locator.testId("W-HOME-01.welcome.rate-films");
    /** Mobile only: opens Film twins from the app bar (the web has /twins). */
    public static final Locator FILM_TWINS = Locator.testId("M-HOME-01.film-twins");

    /**
     * The bell (C-BELL, FR-12.9): in the app bar it opens the notification center (M-NOTIF-01); in
     * the web header it opens the dropdown of the latest five (W-NOTIF-01).
     */
    public static final Locator BELL = Locator.testId("M-HOME-01.bell").web(Locator.testId("W-NOTIF-01.bell"));
    /** Web only: the unread counter on the bell; gone when nothing is unread. */
    public static final Locator BELL_COUNT = Locator.testId("W-NOTIF-01.count");
}
