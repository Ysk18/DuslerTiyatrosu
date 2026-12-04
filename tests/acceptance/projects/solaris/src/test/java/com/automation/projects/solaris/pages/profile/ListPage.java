package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * A custom list at {@code /lists/<id>} (FR-07.7, FR-07.8). App: M-LISTS-04 ({@code list_screen.dart}) with the
 * add-films sheet {@code M-LISTS-04.add-sheet} and the delete dialog {@code M-LISTS-04.delete-dialog}. Web:
 * {@code ListPage.tsx} (design W-LISTS-03) with {@code AddFilmsDialog} and {@code DeleteListDialog}. Rows are keyed
 * by film id: the seeded films Inception (27205) and Interstellar (157336) have their own constants.
 */
public class ListPage {

    // TODO(locator): the web list page (<article> in ListPage.tsx) has no test id; suggested W-LISTS-03.
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-LISTS-04").web(Locator.testId(""));

    /** Mobile only: "A list by <username>", which opens the owner's cinema. */
    public static final Locator OWNER = Locator.testId("M-LISTS-04.owner");

    /** Web only: "Report list", shown to a signed-in visitor (not the owner). */
    public static final Locator REPORT = Locator.testId("W-LISTS-03.report");

    // TODO(locator): web "Add films", "Edit list", "Delete list" (ListPage.tsx) have no test ids; suggested
    // W-LISTS-03.add-films, W-LISTS-03.edit, W-LISTS-03.delete like the app.
    public static final Locator ADD_FILMS = Locator.testId("M-LISTS-04.add-films").web(Locator.testId(""));

    public static final Locator EDIT = Locator.testId("M-LISTS-04.edit").web(Locator.testId(""));
    public static final Locator DELETE = Locator.testId("M-LISTS-04.delete").web(Locator.testId(""));

    /** The film search field of the add-films sheet (web: "Add films" dialog). */
    public static final Locator SEARCH_FIELD = Locator.testId("M-LISTS-04.add-sheet.query")
            .web(Locator.css("[role=\"dialog\"] input[type=\"search\"]"));

    /** Mobile only: the search button of the sheet; the web searches while typing. */
    public static final Locator SEARCH = Locator.testId("M-LISTS-04.add-sheet.search");

    // TODO(locator): web search results (FilmSearch.tsx) have no test ids; suggested W-LISTS-03.result-<filmId>.
    public static final Locator RESULT_INCEPTION =
            Locator.testId("M-LISTS-04.add-sheet.result-27205").web(Locator.testId(""));

    public static final Locator RESULT_INTERSTELLAR =
            Locator.testId("M-LISTS-04.add-sheet.result-157336").web(Locator.testId(""));

    /** Web only: "Done", the add-films dialog's only data-close button. */
    public static final Locator DONE_ADDING = Locator.css("[role=\"dialog\"] button[data-close]");

    /** A film of the list: the app's row, the web's poster (image, or title frame). */
    public static final Locator INCEPTION = Locator.testId("M-LISTS-04.film-27205")
            .web(Locator.css("article ol [aria-label=\"Inception\"], article ol img[alt=\"Inception\"]"));

    public static final Locator INTERSTELLAR = Locator.testId("M-LISTS-04.film-157336")
            .web(Locator.css("article ol [aria-label=\"Interstellar\"], article ol img[alt=\"Interstellar\"]"));

    public static final Locator INTERSTELLAR_UP = Locator.testId("M-LISTS-04.film-157336.up")
            .web(Locator.css("[aria-label=\"Move up: Interstellar\"]"));

    public static final Locator INCEPTION_REMOVE = Locator.testId("M-LISTS-04.film-27205.remove")
            .web(Locator.css("[aria-label=\"Remove from list: Inception\"]"));

    /** "Delete this list?" → "Delete list". */
    // TODO(locator): web DeleteListDialog's delete button has no test id; suggested W-LISTS-03.delete-dialog.confirm.
    public static final Locator DELETE_CONFIRM =
            Locator.testId("M-LISTS-04.delete-dialog.confirm").web(Locator.testId(""));

    /** "Delete this list?" → "Cancel" (web: the dialog's only data-close button). */
    public static final Locator DELETE_CANCEL = Locator.testId("M-LISTS-04.delete-dialog.cancel")
            .web(Locator.css("[role=\"dialog\"] button[data-close]"));
}
