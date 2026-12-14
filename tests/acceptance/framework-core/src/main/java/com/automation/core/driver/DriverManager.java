package com.automation.core.driver;

import com.automation.core.config.ConfigManager;
import io.appium.java_client.AppiumDriver;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import org.openqa.selenium.WebDriver;
import org.openqa.selenium.remote.RemoteWebDriver;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * One driver per thread (Appium for Android/iOS, Selenium for web), so scenarios can later run in
 * parallel. The Cucumber hooks call {@link #start()} and {@link #quit()}; steps only call {@link #get()}.
 */
public final class DriverManager {

    private static final Logger log = LoggerFactory.getLogger(DriverManager.class);
    private static final ThreadLocal<WebDriver> DRIVER = new ThreadLocal<>();
    private static final Set<WebDriver> ALL = ConcurrentHashMap.newKeySet();

    static {
        Runtime.getRuntime().addShutdownHook(new Thread(DriverManager::quitAll, "driver-quit-all"));
    }

    private DriverManager() {}

    /** Starts a session for this thread, or returns the existing one. */
    public static WebDriver start() {
        WebDriver driver = DRIVER.get();
        if (driver == null) {
            driver = DriverFactory.create(ConfigManager.get());
            DRIVER.set(driver);
            ALL.add(driver);
            log.info("Session {} started", sessionId(driver));
        }
        return driver;
    }

    /** The driver of this thread. Cast-free for everything Selenium's {@link WebDriver} offers. */
    public static WebDriver get() {
        WebDriver driver = DRIVER.get();
        if (driver == null) {
            throw new IllegalStateException("No driver session on this thread. Sessions are started by the "
                    + "framework's @Before hook - make sure 'com.automation.core.hooks' is in cucumber.glue "
                    + "and the scenario is not tagged @no-driver.");
        }
        return driver;
    }

    /** The Appium driver, for mobile-only commands. Fails clearly when running on web. */
    public static AppiumDriver appium() {
        WebDriver driver = get();
        if (driver instanceof AppiumDriver appium) {
            return appium;
        }
        throw new IllegalStateException("This needs an Appium (Android/iOS) session, but the current session is "
                + driver.getClass().getSimpleName() + " (platform=" + ConfigManager.get().platform().key() + ")");
    }

    public static boolean isStarted() {
        return DRIVER.get() != null;
    }

    public static void quit() {
        WebDriver driver = DRIVER.get();
        DRIVER.remove();
        if (driver != null) {
            ALL.remove(driver);
            quitQuietly(driver);
        }
    }

    private static void quitAll() {
        ALL.forEach(DriverManager::quitQuietly);
        ALL.clear();
    }

    private static void quitQuietly(WebDriver driver) {
        try {
            driver.quit();
        } catch (RuntimeException e) {
            log.warn("Ignoring error while closing session: {}", e.getMessage());
        }
    }

    private static Object sessionId(WebDriver driver) {
        if (driver instanceof AppiumDriver appium) {
            return appium.getSessionId();
        }
        if (driver instanceof RemoteWebDriver remote) {
            return remote.getSessionId();
        }
        return driver.getClass().getSimpleName();
    }
}
