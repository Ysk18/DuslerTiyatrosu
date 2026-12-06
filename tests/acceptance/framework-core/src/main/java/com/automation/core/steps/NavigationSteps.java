package com.automation.core.steps;

import com.automation.core.config.ConfigManager;
import com.automation.core.config.FrameworkConfig;
import com.automation.core.data.TestData;
import com.automation.core.driver.DriverManager;
import com.automation.core.driver.WebUrls;
import io.cucumber.java.en.Given;
import io.cucumber.java.en.When;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/** Web-only navigation steps: opening an address and the browser's Back and Forward buttons. */
public class NavigationSteps {

    private static final Logger log = LoggerFactory.getLogger(NavigationSteps.class);

    /**
     * {@code Given I open "/login"}: loads {@code web.baseUrl} + path, or a full URL as-is.
     * {@code ${...}} placeholders are resolved; the log shows the placeholder form.
     */
    @Given("I open {string}")
    public void iOpen(String target) {
        StepGuards.requireWeb("I open \"" + target + "\"");
        FrameworkConfig config = ConfigManager.get();
        String url = WebUrls.resolve(config.find("web.baseUrl").orElse(null), TestData.resolve(target));
        log.info("Open {}", target.contains("${") ? target : url);
        DriverManager.get().get(url);
    }

    /**
     * {@code When I go back in the browser}: the browser's Back button (web only). Follow it with
     * {@code Then I should be on "<Page>" page}, which waits for the page to show.
     */
    @When("I go back in the browser")
    public void iGoBack() {
        StepGuards.requireWeb("I go back in the browser");
        log.info("Browser back");
        DriverManager.get().navigate().back();
    }

    /** {@code When I go forward in the browser}: the browser's Forward button (web only). */
    @When("I go forward in the browser")
    public void iGoForward() {
        StepGuards.requireWeb("I go forward in the browser");
        log.info("Browser forward");
        DriverManager.get().navigate().forward();
    }
}
