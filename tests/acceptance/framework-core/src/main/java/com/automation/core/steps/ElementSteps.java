package com.automation.core.steps;

import com.automation.core.actions.ElementActions;
import com.automation.core.data.TestData;
import com.automation.core.pages.ElementRef;
import com.automation.core.pages.PageException;
import io.cucumber.datatable.DataTable;
import io.cucumber.java.en.Then;
import io.cucumber.java.en.When;
import java.time.Duration;
import java.util.ArrayList;
import java.util.List;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * Generic element steps. An element is the name of a Locator constant on the current page
 * ({@code "LOGIN_BUTTON"}) or on another page ({@code "HomePage.MENU_BUTTON"}).
 */
public class ElementSteps {

    private static final Logger log = LoggerFactory.getLogger(ElementSteps.class);

    /** {@code When I tap on "LOGIN_BUTTON"}. */
    @When("I tap on {string}")
    public void iTapOn(String element) {
        ElementActions.tap(ElementRef.resolve(element));
    }

    /**
     * {@code When I scroll to "SAVE_BUTTON"}: scrolls until the element is on screen. On a phone,
     * rows below the screen are not visible (a Flutter app leaves them out of what Appium sees):
     * scroll to them before tapping or checking them.
     */
    @When("I scroll to {string}")
    public void iScrollTo(String element) {
        ElementActions.scrollTo(ElementRef.resolve(element));
    }

    /**
     * {@code When I send "${valid.username}" to "USERNAME_FIELD"}. {@code ${...}} placeholders come
     * from test data; the log shows the placeholder, never the resolved (possibly secret) value.
     */
    @When("I send {string} to {string}")
    public void iSendTo(String text, String element) {
        ElementRef ref = ElementRef.resolve(element);
        log.info("Type \"{}\" into {}", text, ref.label());
        ElementActions.type(ref, TestData.resolve(text));
    }

    /**
     * <pre>
     * Then I verify page for following items
     *   | USERNAME_FIELD |
     *   | LOGIN_BUTTON   |
     * </pre>
     * All listed elements must be visible. They share one timeout, and every missing element is
     * reported together rather than stopping at the first.
     */
    @Then("I verify page for following items")
    public void iVerifyPageForFollowingItems(DataTable items) {
        List<String> keys = items.asList().stream().map(String::trim).filter(s -> !s.isEmpty()).toList();
        if (keys.isEmpty()) {
            throw new PageException("'I verify page for following items' needs a table with at least one element");
        }
        List<String> problems = new ArrayList<>();
        long deadline = System.nanoTime() + ElementActions.defaultTimeout().toNanos();
        for (String key : keys) {
            try {
                ElementRef ref = ElementRef.resolve(key);
                Duration remaining = Duration.ofNanos(Math.max(0, deadline - System.nanoTime()));
                if (ElementActions.findVisible(ref, remaining).isEmpty()) {
                    problems.add(ElementActions.describe(ref) + " is not visible");
                } else {
                    log.info("Visible: {}", ref.label());
                }
            } catch (PageException e) {
                problems.add(e.getMessage());
            }
        }
        if (!problems.isEmpty()) {
            throw new AssertionError("Page verification failed (" + problems.size() + " of " + keys.size()
                    + "):\n  - " + String.join("\n  - ", problems));
        }
    }

    /**
     * {@code Then "DELETE_BUTTON" should not be visible}: no matching element is shown. Passes at once
     * when the element is missing or hidden, otherwise waits up to {@code timeout.explicit} for it
     * to disappear. Works on web and mobile. Because a screen that has not loaded yet shows nothing,
     * check something that IS on the screen first (e.g. {@code I should be on ... page}).
     */
    @Then("{string} should not be visible")
    public void shouldNotBeVisible(String element) {
        ElementRef ref = ElementRef.resolve(element);
        ElementActions.waitNotVisible(ref, ElementActions.defaultTimeout());
        log.info("Not visible: {}", ref.label());
    }
}
