package com.automation.core.steps;

import com.automation.core.actions.ElementActions;
import com.automation.core.actions.KeyPress;
import com.automation.core.pages.ElementRef;
import io.cucumber.java.en.Then;
import io.cucumber.java.en.When;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * Keyboard steps (web only): press a key on whatever has the focus, and check which element has
 * the focus, e.g. for skip links and keyboard navigation. On Android and iOS they fail with a hint:
 * the app has no hardware keyboard focus that WebDriver can read the same way on both platforms.
 */
public class KeyboardSteps {

    private static final Logger log = LoggerFactory.getLogger(KeyboardSteps.class);

    /** {@code When I press "Tab"}, {@code "Enter"}, {@code "Escape"}, {@code "Shift+Tab"} (see {@link KeyPress}). */
    @When("I press {string}")
    public void iPress(String key) {
        StepGuards.requireWeb("I press \"" + key + "\"");
        ElementActions.press(KeyPress.parse(key));
    }

    /** {@code Then "MAIN_CONTENT" should have the keyboard focus}: waits up to {@code timeout.explicit}. */
    @Then("{string} should have the keyboard focus")
    public void shouldHaveFocus(String element) {
        StepGuards.requireWeb("\"" + element + "\" should have the keyboard focus");
        ElementRef ref = ElementRef.resolve(element);
        ElementActions.waitFocused(ref, ElementActions.defaultTimeout());
        log.info("Focused: {}", ref.label());
    }
}
