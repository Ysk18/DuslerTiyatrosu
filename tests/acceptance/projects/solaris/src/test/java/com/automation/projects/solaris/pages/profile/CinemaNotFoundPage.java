package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * "Cinema not found": an unknown username, or a cinema its owner keeps private (FR-07.8, FR-02.5). The app shows
 * the one not-found screen (M-SYSTEM-01, {@code NotFoundScreen}); the web shows its own section in
 * {@code CinemaPage.tsx}.
 */
public class CinemaNotFoundPage {

    // TODO(locator): the web "Cinema not found" section (CinemaPage.tsx, lobby.status === 'hidden') has no test id;
    // suggested W-SYSTEM-01, the id of the web's other not-found page.
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SYSTEM-01").web(Locator.testId(""));
}
