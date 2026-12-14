package com.automation.projects.solaris.pages.privacy;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Profile preview (mobile M-PRIVACY-02): my cinema as a visitor, a logged-in user or a match sees it. */
public class ProfilePreviewPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PRIVACY-02");

    public static final Locator SENTENCE = Locator.testId("M-PRIVACY-02.sentence");

    public static final Locator VIEWER_MATCH = Locator.testId("M-PRIVACY-02.viewer.match");

    /** The "not found" a hidden profile previews as (M-PRIVACY-02.preview-as-visitor-profile-private). */
    public static final Locator NOT_FOUND = Locator.testId("M-PRIVACY-02.not-found");

    public static final Locator EXIT = Locator.testId("M-PRIVACY-02.exit");
}
