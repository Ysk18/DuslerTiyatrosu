package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * Edit name and bio (FR-07.3): the edit mode of My cinema on the web ({@code W-PROFILE-05.edit}, opened with
 * "Edit cinema") and its own screen in the app (M-PROFILE-04). Leaving with changes asks first (web: "Leave
 * without saving?").
 */
public class AboutEditorPage {

    @PageAnchor
    public static final Locator SCREEN =
            Locator.testId("M-PROFILE-04").web(Locator.testId("W-PROFILE-05.edit"));

    /** Display name, 1–50 characters. */
    public static final Locator NAME =
            Locator.testId("M-PROFILE-04.name").web(Locator.testId("W-PROFILE-05.edit.name"));

    /** Bio, at most 300 characters; blank removes it. */
    public static final Locator BIO =
            Locator.testId("M-PROFILE-04.bio").web(Locator.testId("W-PROFILE-05.edit.bio"));

    public static final Locator SAVE =
            Locator.testId("M-PROFILE-04.save").web(Locator.testId("W-PROFILE-05.edit.save"));

    public static final Locator CANCEL =
            Locator.testId("M-PROFILE-04.close").web(Locator.testId("W-PROFILE-05.edit.cancel"));

    /** Web only: a refusal (content filter, save failed) inside the dialog. */
    public static final Locator ERROR = Locator.css("[data-testid=\"W-PROFILE-05.edit\"] [role=\"alert\"]");

    /** "Discard changes?" */
    public static final Locator DISCARD_DIALOG = Locator.testId("M-PROFILE-04.discard-dialog")
            .web(Locator.testId("W-PROFILE-05.leave-dialog"));

    /** "Keep editing". */
    public static final Locator KEEP_EDITING = Locator.testId("M-PROFILE-04.discard-dialog.cancel")
            .web(Locator.testId("W-PROFILE-05.leave-dialog.cancel"));

    /** "Discard". */
    public static final Locator DISCARD = Locator.testId("M-PROFILE-04.discard-dialog.confirm")
            .web(Locator.testId("W-PROFILE-05.leave-dialog.confirm"));
}
