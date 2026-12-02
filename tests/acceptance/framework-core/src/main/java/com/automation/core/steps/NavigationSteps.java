package com.automation.core.steps;

import com.automation.core.config.ConfigManager;
import com.automation.core.config.FrameworkConfig;
import com.automation.core.data.TestData;
import com.automation.core.driver.DriverManager;
import com.automation.core.driver.WebUrls;
import com.automation.core.pages.PageException;
import io.cucumber.java.en.Given;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/** Web-only navigation steps. */
public class NavigationSteps {

    private static final Logger log = LoggerFactory.getLogger(NavigationSteps.class);

    /**
     * {@code Given I open "/login"}: loads {@code web.baseUrl} + path, or a full URL as-is.
     * {@code ${...}} placeholders are resolved; the log shows the placeholder form.
     */
    @Given("I open {string}")
    public void iOpen(String target) {
        FrameworkConfig config = ConfigManager.get();
        if (config.platform().isMobile()) {
            throw new PageException("'I open \"" + target + "\"' only works on web (platform=web); the current "
                    + "platform is " + config.platform().key() + ". Tag web-only scenarios, e.g. @web, and filter "
                    + "with -Dcucumber.filter.tags.");
        }
        String url = WebUrls.resolve(config.find("web.baseUrl").orElse(null), TestData.resolve(target));
        log.info("Open {}", target.contains("${") ? target : url);
        DriverManager.get().get(url);
    }
}
