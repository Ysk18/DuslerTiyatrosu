package com.automation.core.actions;

import com.automation.core.config.ConfigManager;
import com.automation.core.config.Platform;
import com.automation.core.driver.DriverManager;
import com.automation.core.pages.ElementRef;
import java.time.Duration;
import java.util.List;
import java.util.Optional;
import org.openqa.selenium.By;
import org.openqa.selenium.HasCapabilities;
import org.openqa.selenium.Keys;
import org.openqa.selenium.StaleElementReferenceException;
import org.openqa.selenium.WebDriverException;
import org.openqa.selenium.WebElement;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * Element interactions with built-in waiting. Every action waits up to {@code timeout.explicit}
 * seconds for the element to be visible (and enabled, for taps), so steps never need sleeps.
 */
public final class ElementActions {

    private static final Logger log = LoggerFactory.getLogger(ElementActions.class);

    private ElementActions() {}

    public static Duration defaultTimeout() {
        return Duration.ofSeconds(ConfigManager.get().getInt("timeout.explicit", 15));
    }

    public static void tap(ElementRef element) {
        log.info("Tap {}", element.label());
        By by = element.by(platform());
        Waits.until(defaultTimeout(), () -> {
            WebElement el = firstVisible(by);
            if (el == null || !el.isEnabled()) {
                return null;
            }
            el.click();
            return Boolean.TRUE;
        }, () -> "Cannot tap " + describe(element) + ": not visible and enabled");
    }

    /** Clears the field (if it supports clearing) and types {@code text}. */
    public static void type(ElementRef element, String text) {
        By by = element.by(platform());
        Waits.until(defaultTimeout(), () -> {
            WebElement el = firstVisible(by);
            if (el == null) {
                return null;
            }
            try {
                if (platform() == Platform.WEB) {
                    clearWithKeys(el);
                } else {
                    el.clear();
                }
            } catch (StaleElementReferenceException e) {
                throw e;
            } catch (WebDriverException e) {
                log.debug("{} cannot be cleared: {}", element.label(), e.getMessage());
            }
            el.sendKeys(text);
            return Boolean.TRUE;
        }, () -> "Cannot type into " + describe(element) + ": not visible");
    }

    /**
     * Web: WebElement.clear() empties the field without key or input events, so pages that keep
     * form state in JavaScript (e.g. React controlled inputs) still see the old text. Select-all +
     * Backspace fires real events; clear() remains the fallback.
     */
    private static void clearWithKeys(WebElement el) {
        String value = el.getDomProperty("value");
        if (value == null || value.isEmpty()) {
            return;
        }
        el.sendKeys(Keys.chord(selectAllModifier(), "a"), Keys.BACK_SPACE);
        String after = el.getDomProperty("value");
        if (after != null && !after.isEmpty()) {
            el.clear();
        }
    }

    /** COMMAND on macOS browsers, CONTROL elsewhere (also correct for a remote Selenium Grid node). */
    private static Keys selectAllModifier() {
        if (DriverManager.get() instanceof HasCapabilities hc) {
            org.openqa.selenium.Platform p = hc.getCapabilities().getPlatformName();
            if (p != null && p.is(org.openqa.selenium.Platform.MAC)) {
                return Keys.COMMAND;
            }
        }
        return Keys.CONTROL;
    }

    public static WebElement waitVisible(ElementRef element) {
        return waitVisible(element, defaultTimeout());
    }

    public static WebElement waitVisible(ElementRef element, Duration timeout) {
        By by = element.by(platform());
        return Waits.until(timeout, () -> firstVisible(by), () -> describe(element) + " is not visible");
    }

    /** The visible element, or empty if it does not appear within {@code timeout}. */
    public static Optional<WebElement> findVisible(ElementRef element, Duration timeout) {
        try {
            return Optional.of(waitVisible(element, timeout));
        } catch (ActionTimeoutException e) {
            return Optional.empty();
        }
    }

    /** {@code LoginPage.LOGIN_BUTTON [accessibilityId("login")]}. */
    public static String describe(ElementRef element) {
        return element.label() + " [" + element.locator().describe(platform()) + "]";
    }

    private static WebElement firstVisible(By by) {
        List<WebElement> found = DriverManager.get().findElements(by);
        for (WebElement el : found) {
            try {
                if (el.isDisplayed()) {
                    return el;
                }
            } catch (StaleElementReferenceException ignored) {
                // the screen changed; the next poll looks again
            }
        }
        return null;
    }

    private static Platform platform() {
        return ConfigManager.get().platform();
    }
}
