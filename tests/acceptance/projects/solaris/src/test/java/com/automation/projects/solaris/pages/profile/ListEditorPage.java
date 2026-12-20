package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * New list / Edit list (FR-07.7): title (1–100 characters) and optional description, and the films, reordered and
 * removed here and saved together with Save (UI-075). App: M-LISTS-03 ({@code list_editor.dart}), where a film's
 * moves and removal are in its ⋯ menu. Web: the list editor page ({@code ListEditor.tsx}, design W-LISTS-04), where
 * the list is also deleted.
 */
public class ListEditorPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-LISTS-03").web(Locator.testId("W-LISTS-04"));

    public static final Locator TITLE = Locator.testId("M-LISTS-03.title").web(Locator.testId("W-LISTS-04.title"));

    public static final Locator DESCRIPTION =
            Locator.testId("M-LISTS-03.description").web(Locator.testId("W-LISTS-04.description"));

    /** "Save list". */
    public static final Locator SAVE = Locator.testId("M-LISTS-03.save").web(Locator.testId("W-LISTS-04.save"));

    public static final Locator CANCEL = Locator.testId("M-LISTS-03.close").web(Locator.testId("W-LISTS-04.cancel"));

    /** App only: a film's ⋯ menu (Move to top, Move up, Move down, Remove from list). */
    public static final Locator INTERSTELLAR_MORE = Locator.testId("M-LISTS-03.film-157336.more");

    public static final Locator INCEPTION_MORE = Locator.testId("M-LISTS-03.film-27205.more");

    /** "Move up" (app: in the open ⋯ menu); the order is saved with Save. */
    public static final Locator INTERSTELLAR_UP = Locator.testId("M-LISTS-03.film-157336.up")
            .web(Locator.css("[aria-label=\"Move up: Interstellar\"]"));

    /** "Remove from list" (app: in the open ⋯ menu); the removal is saved with Save. */
    public static final Locator INCEPTION_REMOVE = Locator.testId("M-LISTS-03.film-27205.remove")
            .web(Locator.css("[aria-label=\"Remove from list: Inception\"]"));

    /** Web only: "Delete list" in the editor, then "Delete this list?" → "Delete list". */
    public static final Locator DELETE = Locator.testId("W-LISTS-04.delete");

    public static final Locator DELETE_CONFIRM = Locator.testId("W-LISTS-04.delete-dialog.confirm");
}
