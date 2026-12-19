package com.automation.projects.solaris.pages.shell;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The web app shell (design W-SYSTEM-05, WBS-16.3; {@code apps/web/src/app/Layout.tsx}): the skip
 * link, the header (logo, search box, account corner) and the main area around every page except
 * the suspended screen. Web only: the app has its own navigation. Scenarios usually reach these
 * elements as {@code "AppShell.LOGO"} while another page is current.
 */
public class AppShell {

    /** The header's main navigation ({@code <nav aria-label="Main">}). */
    @PageAnchor
    public static final Locator HEADER = Locator.testId("W-SYSTEM-05.header");

    /** "Solaris" logo link to "/" (landing for a guest, Home for a member). */
    public static final Locator LOGO = Locator.testId("W-SYSTEM-05.logo");

    /** The header search field (W-SEARCH-01, catalog's SearchBox.tsx). */
    // TODO(locator): no test id in SearchBox.tsx; ask for data-testid="W-SEARCH-01.field" on the <input>.
    public static final Locator SEARCH = Locator.css("header input[aria-label='Search films and people']");

    /**
     * The sidebar's Search link: the way to search on the pages the design draws without the top bar
     * and its search field (the settings, W-ACCOUNT-01).
     */
    public static final Locator SIDEBAR_SEARCH =
            Locator.css("[data-testid='W-SYSTEM-05.sidebar'] a[href='/search']");

    /**
     * A guest's phone header has no search field: Search and Coming soon are icon links there
     * (RR-003, {@code GuestTopBar} in Shell.tsx), found by their accessible names.
     */
    public static final Locator PHONE_SEARCH =
            Locator.css("[data-testid='W-SYSTEM-05.header'] a[aria-label='Search']");

    public static final Locator PHONE_COMING_SOON =
            Locator.css("[data-testid='W-SYSTEM-05.header'] a[aria-label='Coming soon']");

    /** Guest account corner: "Log in" and "Create account" (AccountMenu.tsx). */
    public static final Locator LOG_IN = Locator.testId("W-SYSTEM-05.log-in");

    public static final Locator CREATE_ACCOUNT = Locator.testId("W-SYSTEM-05.create-account");

    /** Member account corner: the "@username" button that opens the user menu (AccountMenu.tsx). */
    public static final Locator USER_MENU = Locator.testId("W-SYSTEM-05.user-menu");

    /** "Log out" in the open user menu. */
    public static final Locator LOG_OUT = Locator.testId("W-SYSTEM-05.log-out");

    /** "Skip to content": hidden until it has keyboard focus, then the first thing on the page. */
    public static final Locator SKIP_TO_CONTENT = Locator.testId("W-SYSTEM-05.skip-to-content");

    /** The page area the skip link jumps to ({@code <main id="content">}). */
    public static final Locator CONTENT = Locator.testId("W-SYSTEM-05.content");
}
