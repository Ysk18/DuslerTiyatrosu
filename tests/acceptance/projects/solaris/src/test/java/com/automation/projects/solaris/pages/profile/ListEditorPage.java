package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * New list / Edit list (FR-07.7): title (1–100 characters) and optional description. App: the M-LISTS-03 sheet
 * ({@code editListTexts} in {@code owner_sheets.dart}). Web: {@code ListTextsDialog} in {@code ListDialogs.tsx}
 * (design W-LISTS-04), which has no test ids yet.
 */
public class ListEditorPage {

    // TODO(locator): web ListTextsDialog has no test id; suggested W-LISTS-04 on its form.
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-LISTS-03").web(Locator.testId(""));

    // TODO(locator): web title field; suggested W-LISTS-04.title.
    public static final Locator TITLE = Locator.testId("M-LISTS-03.title").web(Locator.testId(""));

    // TODO(locator): web description field; suggested W-LISTS-04.description.
    public static final Locator DESCRIPTION = Locator.testId("M-LISTS-03.description").web(Locator.testId(""));

    // TODO(locator): web "Save list"; suggested W-LISTS-04.save.
    public static final Locator SAVE = Locator.testId("M-LISTS-03.save").web(Locator.testId(""));

    /** Web: the dialog's only data-close button ("Cancel"). */
    public static final Locator CANCEL =
            Locator.testId("M-LISTS-03.cancel").web(Locator.css("[role=\"dialog\"] form button[data-close]"));
}
