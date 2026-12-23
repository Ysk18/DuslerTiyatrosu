package com.automation.projects.solaris.pages.admin;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Web only: "Change role for @name" on a user's admin page (W-ADMIN-04, #150; FR-04.3). */
public class ChangeRoleDialog {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("W-ADMIN-04");

    public static final Locator ROLE_USER = Locator.testId("W-ADMIN-04.role-user");
    public static final Locator ROLE_MODERATOR = Locator.testId("W-ADMIN-04.role-moderator");
    public static final Locator ROLE_ADMIN = Locator.testId("W-ADMIN-04.role-admin");

    /** "Your password": every role change is confirmed with the Admin's password (ADR 0037, SR-08). */
    public static final Locator PASSWORD = Locator.testId("W-ADMIN-04.password");

    /** "Make <role>"; disabled while the current role is chosen or the password is empty. */
    public static final Locator CONFIRM = Locator.testId("W-ADMIN-04.confirm");

    public static final Locator ERROR = Locator.testId("W-ADMIN-04.error");

    /** After the dialog closes, on the user's page: "@name is now a Moderator. It applies from their next request." */
    public static final Locator ROLE_CHANGED = Locator.testId("W-ADMIN-04.role-changed");
}
