package com.automation.projects.solaris.pages.privacy;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Privacy settings (mobile M-PRIVACY-01): the profile level, the sections and the preview rows. */
public class PrivacyPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PRIVACY-01");

    public static final Locator PROFILE_PUBLIC = Locator.testId("M-PRIVACY-01.profile.public");

    public static final Locator PROFILE_PRIVATE = Locator.testId("M-PRIVACY-01.profile.private");

    /** "Limited by profile: …" or what the Diary level means. */
    public static final Locator DIARY_EXPLAIN = Locator.testId("M-PRIVACY-01.diary.explain");

    public static final Locator USE_RATINGS_FOR_TWINS = Locator.testId("M-PRIVACY-01.use-ratings-for-twins");

    public static final Locator PREVIEW_VISITOR = Locator.testId("M-PRIVACY-01.preview-visitor");

    public static final Locator PREVIEW_MATCH = Locator.testId("M-PRIVACY-01.preview-match");
}
