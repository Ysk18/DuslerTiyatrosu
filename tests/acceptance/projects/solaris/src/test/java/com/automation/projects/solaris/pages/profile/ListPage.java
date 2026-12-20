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

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-LISTS-04").web(Locator.testId("W-LISTS-03"));

    /** Mobile only: "A list by <username>", which opens the owner's cinema. */
    public static final Locator OWNER = Locator.testId("M-LISTS-04.owner");

    /** Web only: the ⋯ menu (C-SAFETY-MENU), shown to a signed-in visitor (not the owner). */
    public static final Locator MORE = Locator.testId("W-LISTS-03.more");

    /** Web only: "Report list" in the open ⋯ menu. */
    public static final Locator REPORT = Locator.testId("W-LISTS-03.more.report");

    /** "Add films", "Edit list" (and, in the app, "Delete list"): the owner only. */
    public static final Locator ADD_FILMS =
            Locator.testId("M-LISTS-04.add-films").web(Locator.testId("W-LISTS-03.add-films"));

    public static final Locator EDIT = Locator.testId("M-LISTS-04.edit").web(Locator.testId("W-LISTS-03.edit"));
    /** Mobile only: the web deletes a list in its editor (ListEditorPage, W-LISTS-04). */
    public static final Locator DELETE = Locator.testId("M-LISTS-04.delete");

    /** The film search field of the add-films sheet (web: "Add films" dialog). */
    public static final Locator SEARCH_FIELD = Locator.testId("M-LISTS-04.add-sheet.query")
            .web(Locator.testId("W-LISTS-03.add-dialog.search"));

    /** Mobile only: the search button of the sheet; the web searches while typing. */
    public static final Locator SEARCH = Locator.testId("M-LISTS-04.add-sheet.search");

    public static final Locator RESULT_INCEPTION = Locator.testId("M-LISTS-04.add-sheet.result-27205")
            .web(Locator.testId("W-LISTS-03.add-dialog.result-27205"));

    public static final Locator RESULT_INTERSTELLAR = Locator.testId("M-LISTS-04.add-sheet.result-157336")
            .web(Locator.testId("W-LISTS-03.add-dialog.result-157336"));

    /** Adds the ticked films at once: the app sheet's "Add 2 films", the web dialog's "Done" (UI-075). */
    public static final Locator DONE_ADDING = Locator.testId("M-LISTS-04.add-sheet.add")
            .web(Locator.testId("W-LISTS-03.add-dialog.done"));

    /** A film of the list: the app's row, the web's numbered row (its title links to the film). */
    public static final Locator INCEPTION = Locator.testId("M-LISTS-04.film-27205")
            .web(Locator.css("article ol a[href=\"/film/27205\"]"));

    public static final Locator INTERSTELLAR = Locator.testId("M-LISTS-04.film-157336")
            .web(Locator.css("article ol a[href=\"/film/157336\"]"));

    /** "Delete this list?" → "Delete list". */
    public static final Locator DELETE_CONFIRM = Locator.testId("M-LISTS-04.delete-dialog.confirm")
            .web(Locator.testId("W-LISTS-03.delete-dialog.confirm"));

    /** "Delete this list?" → "Cancel". */
    public static final Locator DELETE_CANCEL = Locator.testId("M-LISTS-04.delete-dialog.cancel")
            .web(Locator.testId("W-LISTS-03.delete-dialog.cancel"));
}
