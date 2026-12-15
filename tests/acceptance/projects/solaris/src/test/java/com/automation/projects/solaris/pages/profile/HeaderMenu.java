package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;

/**
 * Web only: the account corner of the header on every page (W-SYSTEM-05, {@code AccountMenu.tsx}). Not a screen,
 * so it has no anchor: scenarios use it as {@code "HeaderMenu.MY_CINEMA"} from whatever page is open. The app's
 * way to My cinema is the Profile tab ({@code HomePage.PROFILE_TAB}).
 */
public class HeaderMenu {

    /** Guests: "Log in". */
    public static final Locator LOG_IN = Locator.testId("W-SYSTEM-05.log-in");

    /** Signed in: the avatar (below 1024 px: the gear on the member's own cinema) that opens the menu. */
    public static final Locator USER_MENU = Locator.testId("W-SYSTEM-05.user-menu");

    /** In the open menu: "My cinema", which opens /u/<own username>. */
    public static final Locator MY_CINEMA = Locator.testId("W-SYSTEM-05.my-cinema");

    public static final Locator SETTINGS = Locator.testId("W-SYSTEM-05.settings");

    public static final Locator LOG_OUT = Locator.testId("W-SYSTEM-05.log-out");
}
