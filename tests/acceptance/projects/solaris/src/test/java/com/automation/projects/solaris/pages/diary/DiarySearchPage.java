package com.automation.projects.solaris.pages.diary;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * App only: the Search tab (M-SEARCH-02, owned by catalog), as the diary scenarios use it to open
 * the diary film's page. The web scenarios open {@code /film/<id>} instead.
 */
public class DiarySearchPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-SEARCH-02");

    public static final Locator FIELD = Locator.testId("M-SEARCH-02.field");

    /**
     * The result row of the diary film ({@code diary.film.title} = Arrival), which opens its page.
     * TODO(locator): film rows have no test id (proposed {@code M-SEARCH-02.film-<id>}); found by the
     * row's text, which starts with the title.
     */
    public static final Locator DIARY_FILM = Locator.androidUiAutomator(
                    "new UiSelector().descriptionStartsWith(\"Arrival\")")
            .ios(Locator.iosPredicate("label BEGINSWITH 'Arrival'"));
}
