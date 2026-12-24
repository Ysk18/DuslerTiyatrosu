package com.automation.projects.solaris.pages.verified;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/** The blue tick application (mobile M-VERIFIED-03, web W-VERIFIED-02; FR-03.1). */
public class VerificationFormPage {
    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-VERIFIED-03").web(Locator.testId("W-VERIFIED-02"));

    /** Account types; the web's is the label of its radio button. */
    public static final Locator TYPE_FILM_CLUB =
            Locator.testId("M-VERIFIED-03.type.film-club").web(Locator.testId("W-VERIFIED-02.type.film-club"));
    public static final Locator TYPE_CRITIC =
            Locator.testId("M-VERIFIED-03.type.critic").web(Locator.testId("W-VERIFIED-02.type.critic"));

    public static final Locator DESCRIPTION =
            Locator.testId("M-VERIFIED-03.description").web(Locator.testId("W-VERIFIED-02.description"));
    /** A description under 20 characters is refused before it is sent (BG-SOC-06; the app). */
    public static final Locator DESCRIPTION_ERROR = Locator.testId("M-VERIFIED-03.description.error");
    /** The supporting link (http or https). */
    public static final Locator LINK = Locator.testId("M-VERIFIED-03.link").web(Locator.testId("W-VERIFIED-02.link"));
    /** Sending failed (the app: also a refused field). */
    public static final Locator ERROR = Locator.testId("M-VERIFIED-03.error").web(Locator.testId("W-VERIFIED-02.error"));
    public static final Locator CANCEL =
            Locator.testId("M-VERIFIED-03.cancel").web(Locator.testId("W-VERIFIED-02.cancel"));
    public static final Locator SEND = Locator.testId("M-VERIFIED-03.send").web(Locator.testId("W-VERIFIED-02.send"));
}
