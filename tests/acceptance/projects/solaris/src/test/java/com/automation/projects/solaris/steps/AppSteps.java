package com.automation.projects.solaris.steps;

import com.automation.core.driver.DriverManager;
import io.appium.java_client.AppiumDriver;
import io.appium.java_client.InteractsWithApps;
import io.appium.java_client.android.StartsActivity;
import io.cucumber.java.en.When;
import java.util.Map;

/**
 * Steps of the Solaris app that the generic framework steps cannot express. Mobile only: run them in
 * scenarios tagged {@code @android} and/or {@code @ios}.
 */
public class AppSteps {

    /**
     * Closes the app completely and starts it again in the same session, keeping its stored data, as a
     * user who swipes the app away and opens it later (FR-01.18).
     */
    @When("I restart the app")
    public void restartTheApp() {
        AppiumDriver driver = DriverManager.appium();
        String app = appId(driver);
        InteractsWithApps apps = (InteractsWithApps) driver;
        apps.terminateApp(app);
        apps.activateApp(app);
    }

    /** The package (Android) or bundle id (iOS) of the app in the foreground: the app under test. */
    private static String appId(AppiumDriver driver) {
        if (driver instanceof StartsActivity android) {
            return android.getCurrentPackage();
        }
        Object info = driver.executeScript("mobile: activeAppInfo");
        if (info instanceof Map<?, ?> map && map.get("bundleId") instanceof String bundleId) {
            return bundleId;
        }
        throw new IllegalStateException("Could not tell which app is in the foreground: " + info);
    }
}
