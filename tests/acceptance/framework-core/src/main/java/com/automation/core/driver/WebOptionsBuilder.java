package com.automation.core.driver;

import com.automation.core.config.ConfigException;
import com.automation.core.config.FrameworkConfig;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import org.openqa.selenium.chrome.ChromeOptions;
import org.openqa.selenium.edge.EdgeOptions;
import org.openqa.selenium.firefox.FirefoxOptions;
import org.openqa.selenium.remote.AbstractDriverOptions;

/**
 * Browser options for {@code platform=web}, from the {@code web.*} keys:
 *
 * <ul>
 *   <li>{@code web.browser}: chrome | firefox | edge</li>
 *   <li>{@code web.headless}: true/false</li>
 *   <li>{@code web.arguments}: extra browser command-line arguments, separated by spaces</li>
 *   <li>{@code web.capability.<name>}: W3C/vendor capabilities, converted like Appium ones
 *       ({@link CapabilityBuilder#convert}). The generic {@code capability.*} keys are Appium-only
 *       and are not used on web.</li>
 * </ul>
 */
public final class WebOptionsBuilder {

    static final List<String> BROWSERS = List.of("chrome", "firefox", "edge");

    private WebOptionsBuilder() {}

    public static String browser(FrameworkConfig config) {
        String browser = config.get("web.browser", "chrome").trim().toLowerCase(Locale.ROOT);
        if (!BROWSERS.contains(browser)) {
            throw new ConfigException("Unknown web.browser '" + browser + "' (from " + config.sourceOf("web.browser")
                    + "). Supported: " + String.join(", ", BROWSERS));
        }
        return browser;
    }

    public static AbstractDriverOptions<?> build(FrameworkConfig config) {
        String browser = browser(config);
        boolean headless = config.getBoolean("web.headless", false);
        List<String> args = config.find("web.arguments")
                .map(a -> Arrays.stream(a.trim().split("\\s+")).filter(s -> !s.isEmpty()).toList())
                .orElse(List.of());

        AbstractDriverOptions<?> options = switch (browser) {
            case "chrome" -> {
                ChromeOptions o = new ChromeOptions();
                if (headless) {
                    o.addArguments("--headless=new");
                }
                o.addArguments(args);
                yield o;
            }
            case "edge" -> {
                EdgeOptions o = new EdgeOptions();
                if (headless) {
                    o.addArguments("--headless=new");
                }
                o.addArguments(args);
                yield o;
            }
            case "firefox" -> {
                FirefoxOptions o = new FirefoxOptions();
                if (headless) {
                    o.addArguments("-headless");
                }
                o.addArguments(args);
                yield o;
            }
            default -> throw new IllegalStateException("unsupported browser " + browser);
        };
        for (Map.Entry<String, String> e : config.capabilities().entrySet()) {
            options.setCapability(e.getKey(), CapabilityBuilder.convert(e.getKey(), e.getValue()));
        }
        return options;
    }
}
