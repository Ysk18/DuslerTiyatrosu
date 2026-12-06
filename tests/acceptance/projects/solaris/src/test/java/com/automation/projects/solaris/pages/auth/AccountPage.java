package com.automation.projects.solaris.pages.auth;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** Settings → Account (web W-ACCOUNT-01, mobile M-ACCOUNT-01 "Account & security"). */
public class AccountPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-ACCOUNT-01").web(Locator.testId("W-ACCOUNT-01"));

    public static final Locator EMAIL = Locator.testId("M-ACCOUNT-01.email").web(Locator.testId("W-ACCOUNT-01.email"));
    public static final Locator USERNAME =
            Locator.testId("M-ACCOUNT-01.username").web(Locator.testId("W-ACCOUNT-01.username"));
    /** The password row; the app shows it only to an account with a password. */
    public static final Locator CHANGE_PASSWORD =
            Locator.testId("M-ACCOUNT-01.password").web(Locator.testId("W-ACCOUNT-01.change-password"));
    public static final Locator LOG_OUT =
            Locator.testId("M-ACCOUNT-01.log-out").web(Locator.testId("W-ACCOUNT-01.log-out"));
    public static final Locator LOG_OUT_EVERYWHERE =
            Locator.testId("M-ACCOUNT-01.log-out-everywhere").web(Locator.testId("W-ACCOUNT-01.log-out-everywhere"));
    public static final Locator DELETE_ACCOUNT =
            Locator.testId("M-ACCOUNT-01.delete-account").web(Locator.testId("W-ACCOUNT-01.delete-account"));

    /** Opens Change username: the app's username row, the web's "Change" button. */
    public static final Locator CHANGE_USERNAME =
            Locator.testId("M-ACCOUNT-01.username").web(Locator.testId("W-ACCOUNT-01.change-username"));

    /** Web only: the toast after a change on this page ("Password changed. …", "Username changed."). */
    public static final Locator TOAST = Locator.testId("W-ACCOUNT-01.toast");

    /** CONNECTED ACCOUNTS: the Google row ("Connected · address" or "Not connected"). */
    public static final Locator GOOGLE =
            Locator.testId("M-ACCOUNT-01.google").web(Locator.testId("W-ACCOUNT-01.google"));

    /** Google's "Continue with Google" button in the row of an account without Google: connects in one step, no password (ADR 0027). */
    public static final Locator CONNECT_GOOGLE =
            Locator.testId("M-ACCOUNT-01.connect-google").web(Locator.testId("W-ACCOUNT-01.connect-google"));

    /** Web only: the PASSKEYS group (FR-01.16), shown where the browser and the server allow passkeys. */
    public static final Locator PASSKEYS = Locator.testId("W-ACCOUNT-01.passkeys");

    /** Web only: a passkey's row (name, provider, dates, Remove). */
    public static final Locator PASSKEY = Locator.testId("W-ACCOUNT-01.passkey");

    /** Web only: "Add a passkey": opens W-ACCOUNT-03.add-a-passkey-browser. */
    public static final Locator ADD_PASSKEY = Locator.testId("W-ACCOUNT-01.add-passkey");

    /** Web only: a passkey row's Remove: opens W-ACCOUNT-03.remove-a-passkey. */
    public static final Locator REMOVE_PASSKEY = Locator.testId("W-ACCOUNT-01.remove-passkey");
}
