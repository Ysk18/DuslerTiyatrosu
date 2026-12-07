package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Edit name and bio (FR-07.3): the dialog of My cinema on the web ({@code W-PROFILE-05.about-dialog},
 * {@code AboutDialog.tsx}, merged in #165) and its own screen in the app (M-PROFILE-04, {@code about_editor.dart},
 * open PR #164). Leaving with changes asks "Discard changes?".
 */
public class AboutEditorPage {

    @PageAnchor
    public static final Locator SCREEN =
            Locator.testId("M-PROFILE-04").web(Locator.testId("W-PROFILE-05.about-dialog"));

    /** Display name, 1–50 characters. */
    public static final Locator NAME =
            Locator.testId("M-PROFILE-04.name").web(Locator.testId("W-PROFILE-05.about-dialog.name"));

    /** Bio, at most 300 characters; blank removes it. */
    public static final Locator BIO =
            Locator.testId("M-PROFILE-04.bio").web(Locator.testId("W-PROFILE-05.about-dialog.bio"));

    public static final Locator SAVE =
            Locator.testId("M-PROFILE-04.save").web(Locator.testId("W-PROFILE-05.about-dialog.save"));

    public static final Locator CANCEL =
            Locator.testId("M-PROFILE-04.cancel").web(Locator.testId("W-PROFILE-05.about-dialog.cancel"));

    /** Web only: a refusal (content filter, save failed) inside the dialog. */
    public static final Locator ERROR = Locator.css("[data-testid=\"W-PROFILE-05.about-dialog\"] [role=\"alert\"]");

    /** "Discard changes?" */
    public static final Locator DISCARD_DIALOG = Locator.testId("M-PROFILE-04.discard-dialog")
            .web(Locator.testId("W-PROFILE-05.about-dialog.discard-dialog"));

    /** "Keep editing". */
    public static final Locator KEEP_EDITING = Locator.testId("M-PROFILE-04.discard-dialog.cancel")
            .web(Locator.testId("W-PROFILE-05.about-dialog.discard-dialog.cancel"));

    /** "Discard". */
    public static final Locator DISCARD = Locator.testId("M-PROFILE-04.discard-dialog.confirm")
            .web(Locator.testId("W-PROFILE-05.about-dialog.discard-dialog.confirm"));
}
