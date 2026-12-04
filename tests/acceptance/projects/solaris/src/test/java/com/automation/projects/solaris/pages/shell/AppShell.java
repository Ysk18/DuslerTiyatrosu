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
    // TODO(locator): no test id in Layout.tsx; ask for data-testid="W-SYSTEM-05.header" on the <nav>.
    @PageAnchor
    public static final Locator HEADER = Locator.css("header nav[aria-label='Main']");

    /** "Solaris" logo link to "/" (landing for a guest, Home for a member). */
    // TODO(locator): no test id in Layout.tsx; ask for data-testid="W-SYSTEM-05.logo" on the logo <Link>.
    public static final Locator LOGO = Locator.css("header a[aria-label='Solaris home']");

    /** The header search field (W-SEARCH-01, catalog's SearchBox.tsx). */
    // TODO(locator): no test id in SearchBox.tsx; ask for data-testid="W-SEARCH-01.field" on the <input>.
    public static final Locator SEARCH = Locator.css("header input[aria-label='Search films and people']");

    /** Guest account corner: "Log in" and "Create account" (AccountMenu.tsx). */
    public static final Locator LOG_IN = Locator.testId("W-SYSTEM-05.log-in");

    public static final Locator CREATE_ACCOUNT = Locator.testId("W-SYSTEM-05.create-account");

    /** Member account corner: the "@username" button that opens the user menu (AccountMenu.tsx). */
    public static final Locator USER_MENU = Locator.testId("W-SYSTEM-05.user-menu");

    /** "Log out" in the open user menu. */
    public static final Locator LOG_OUT = Locator.testId("W-SYSTEM-05.log-out");

    /** "Skip to content": hidden until it has keyboard focus, then the first thing on the page. */
    // TODO(locator): no test id in Layout.tsx; ask for data-testid="W-SYSTEM-05.skip-to-content".
    public static final Locator SKIP_TO_CONTENT = Locator.css("a[href='#content']");

    /** The page area the skip link jumps to ({@code <main id="content">}). */
    // TODO(locator): no test id in Layout.tsx; ask for data-testid="W-SYSTEM-05.content" on <main>.
    public static final Locator CONTENT = Locator.css("main#content");
}
