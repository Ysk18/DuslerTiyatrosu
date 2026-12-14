package com.automation.core.driver;

import com.automation.core.config.ConfigException;
import com.automation.core.config.FrameworkConfig;
import io.appium.java_client.android.AndroidDriver;
import io.appium.java_client.ios.IOSDriver;
import io.appium.java_client.remote.options.BaseOptions;
import java.net.URI;
import java.net.URL;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.openqa.selenium.Dimension;
import org.openqa.selenium.WebDriver;
import org.openqa.selenium.WebDriverException;
import org.openqa.selenium.chrome.ChromeDriver;
import org.openqa.selenium.chrome.ChromeOptions;
import org.openqa.selenium.edge.EdgeDriver;
import org.openqa.selenium.edge.EdgeOptions;
import org.openqa.selenium.firefox.FirefoxDriver;
import org.openqa.selenium.firefox.FirefoxOptions;
import org.openqa.selenium.remote.AbstractDriverOptions;
import org.openqa.selenium.remote.RemoteWebDriver;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/** Creates an Android/iOS Appium session or a web browser session from the configuration. */
public final class DriverFactory {

    private static final Logger log = LoggerFactory.getLogger(DriverFactory.class);
    private static final Pattern WINDOW_SIZE = Pattern.compile("(\\d+)\\s*[xX]\\s*(\\d+)");

    private DriverFactory() {}

    public static WebDriver create(FrameworkConfig config) {
        return config.platform().isMobile() ? createMobile(config) : createWeb(config);
    }

    private static WebDriver createMobile(FrameworkConfig config) {
        URL server = AppiumServerManager.serverUrl(config);
        BaseOptions<?> options = CapabilityBuilder.build(config);
        log.info("Creating {} session on {} (device profile '{}') with capabilities {}",
                config.platform().key(), server, config.device(), options.asMap());
        try {
            return switch (config.platform()) {
                case ANDROID -> new AndroidDriver(server, options);
                case IOS -> new IOSDriver(server, options);
                case WEB -> throw new IllegalStateException("not a mobile platform");
            };
        } catch (WebDriverException e) {
            throw new IllegalStateException("Appium could not start the " + config.platform().key()
                    + " session (device profile '" + config.device() + "'). Is the device/emulator running "
                    + "and visible (adb devices / xcrun simctl list)? Appium said: " + firstLine(e.getMessage()), e);
        }
    }

    private static WebDriver createWeb(FrameworkConfig config) {
        AbstractDriverOptions<?> options = WebOptionsBuilder.build(config);
        String browser = WebOptionsBuilder.browser(config);
        String remote = config.find("web.remoteUrl").orElse(null);
        log.info("Creating {} session {} (device profile '{}') with capabilities {}", browser,
                remote == null ? "locally" : "on " + remote, config.device(), options.asMap());
        WebDriver driver;
        try {
            if (remote != null) {
                driver = new RemoteWebDriver(parseUrl("web.remoteUrl", remote), options);
            } else {
                driver = switch (browser) {
                    case "chrome" -> new ChromeDriver((ChromeOptions) options);
                    case "firefox" -> new FirefoxDriver((FirefoxOptions) options);
                    case "edge" -> new EdgeDriver((EdgeOptions) options);
                    default -> throw new IllegalStateException("unsupported browser " + browser);
                };
            }
        } catch (WebDriverException e) {
            throw new IllegalStateException("Could not start " + browser + " (device profile '" + config.device()
                    + "'). " + (remote == null
                            ? "Selenium Manager downloads the driver (and the browser if it is missing) on first use, "
                                    + "which needs internet access; or set web.remoteUrl to a Selenium Grid."
                            : "Is the Selenium Grid at " + remote + " running?")
                    + " Selenium said: " + firstLine(e.getMessage()), e);
        }
        try {
            config.find("web.windowSize").ifPresent(size -> driver.manage().window().setSize(windowSize(size)));
        } catch (RuntimeException e) {
            driver.quit();
            throw e;
        }
        return driver;
    }

    /** {@code 1366x900} → {@link Dimension}. */
    static Dimension windowSize(String value) {
        Matcher m = WINDOW_SIZE.matcher(value.trim().toLowerCase(Locale.ROOT));
        if (!m.matches()) {
            throw new ConfigException("web.windowSize must look like 1366x900 but is '" + value + "'");
        }
        return new Dimension(Integer.parseInt(m.group(1)), Integer.parseInt(m.group(2)));
    }

    private static URL parseUrl(String key, String value) {
        try {
            return URI.create(value).toURL();
        } catch (Exception e) {
            throw new ConfigException(key + " is not a valid URL: '" + value + "'");
        }
    }

    private static String firstLine(String message) {
        if (message == null) {
            return "(no message)";
        }
        int nl = message.indexOf('\n');
        return nl < 0 ? message : message.substring(0, nl);
    }
}
