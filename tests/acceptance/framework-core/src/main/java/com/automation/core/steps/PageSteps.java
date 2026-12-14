package com.automation.core.steps;

import com.automation.core.actions.ElementActions;
import com.automation.core.pages.CurrentPage;
import com.automation.core.pages.ElementRef;
import com.automation.core.pages.PageDefinition;
import com.automation.core.pages.PageException;
import com.automation.core.pages.PageRegistry;
import io.cucumber.java.en.Given;
import io.cucumber.java.en.Then;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/** Choosing which page's elements the following steps refer to. Usable any number of times. */
public class PageSteps {

    private static final Logger log = LoggerFactory.getLogger(PageSteps.class);

    /** {@code Given I use "LoginPage" page}: switch the current page (no check on screen). */
    @Given("I use {string} page")
    public void iUsePage(String pageName) {
        PageDefinition page = PageRegistry.current().page(pageName);
        CurrentPage.set(page);
        log.info("Current page: {}", page.name());
    }

    /** {@code Then I should be on "HomePage" page}: switch and wait until its @PageAnchor is visible. */
    @Then("I should be on {string} page")
    public void iShouldBeOnPage(String pageName) {
        PageDefinition page = PageRegistry.current().page(pageName);
        String anchor = page.anchor().orElseThrow(() -> new PageException(page.name()
                + " has no @PageAnchor. Mark the element that proves the page is shown with @PageAnchor in "
                + page.type().getName() + ", or use: I use \"" + page.name() + "\" page"));
        ElementActions.waitVisible(ElementRef.of(page, anchor));
        CurrentPage.set(page);
        log.info("On page: {}", page.name());
    }
}
