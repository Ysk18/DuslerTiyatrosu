package com.automation.projects.solaris.pages.profile;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The photo sheet of the app (M-PROFILE-03 {@code .photo-source}, {@code photo_editor.dart}), opened by
 * {@link MyCinemaPage#CHANGE_PHOTO}. App only: the web opens the browser's file picker instead (W-PROFILE-02).
 */
public class ProfilePhotoPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PROFILE-03");

    /** "Choose from library". */
    public static final Locator LIBRARY = Locator.testId("M-PROFILE-03.library");

    /** "Take a photo". */
    public static final Locator CAMERA = Locator.testId("M-PROFILE-03.camera");

    /** "Remove photo", only when the profile has a photo. */
    public static final Locator REMOVE = Locator.testId("M-PROFILE-03.remove");
}
