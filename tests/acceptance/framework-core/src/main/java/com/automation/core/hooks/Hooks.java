package com.automation.core.hooks;

import com.automation.core.config.ConfigManager;
import com.automation.core.config.FrameworkConfig;
import com.automation.core.driver.DriverManager;
import com.automation.core.pages.CurrentPage;
import io.cucumber.java.After;
import io.cucumber.java.Before;
import io.cucumber.java.Scenario;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * Scenario lifecycle: start the driver session (Appium or browser) before, collect evidence on
 * failure, close after.
 * Scenarios tagged {@code @no-driver} run without a session.
 */
public class Hooks {

    public static final String NO_DRIVER_TAG = "@no-driver";

    private static final Logger log = LoggerFactory.getLogger(Hooks.class);

    @Before(order = 0)
    public void startScenario(Scenario scenario) {
        CurrentPage.clear();
        log.info("=== Scenario: {} ({})", scenario.getName(), scenario.getUri());
        if (!scenario.getSourceTagNames().contains(NO_DRIVER_TAG)) {
            DriverManager.start();
        }
    }

    @After(order = 0)
    public void finishScenario(Scenario scenario) {
        FrameworkConfig config = ConfigManager.get();
        try {
            if (scenario.isFailed() && DriverManager.isStarted()) {
                Evidence.captureFailure(scenario, config);
            }
        } finally {
            CurrentPage.clear();
            if (!config.getBoolean("driver.reuseBetweenScenarios", false)) {
                DriverManager.quit();
            }
            log.info("=== {}: {}", scenario.getStatus(), scenario.getName());
        }
    }
}
