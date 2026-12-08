package com.automation.projects.solaris.pages.catalog;

import com.automation.core.pages.Locator;
import com.automation.core.pages.annotations.PageAnchor;

/**
 * The person page (web W-PERSON-01 at {@code /person/:id}, mobile M-PERSON-01; FR-05.4). The filmography is
 * keyed by role and TMDB film id ({@code .directed.<id>}, {@code .acted.<id>}): in the seed, Christopher Nolan
 * (525) directed Inception (27205) and Interstellar (157336), and Leonardo DiCaprio (6193) acted in Inception.
 */
public class PersonPage {

    @PageAnchor
    public static final Locator SCREEN = Locator.testId("M-PERSON-01").web(Locator.testId("W-PERSON-01"));

    public static final Locator NAME = Locator.testId("M-PERSON-01.name").web(Locator.testId("W-PERSON-01.name"));

    public static final Locator DIRECTED_INCEPTION =
            Locator.testId("M-PERSON-01.directed.27205").web(Locator.testId("W-PERSON-01.directed.27205"));

    public static final Locator DIRECTED_INTERSTELLAR =
            Locator.testId("M-PERSON-01.directed.157336").web(Locator.testId("W-PERSON-01.directed.157336"));

    public static final Locator ACTED_INCEPTION =
            Locator.testId("M-PERSON-01.acted.27205").web(Locator.testId("W-PERSON-01.acted.27205"));

    public static final Locator ATTRIBUTION =
            Locator.testId("M-PERSON-01.attribution").web(Locator.testId("W-PERSON-01.attribution"));
}
