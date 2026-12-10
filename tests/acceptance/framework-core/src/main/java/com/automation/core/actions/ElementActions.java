package com.automation.core.actions;

import com.automation.core.config.ConfigManager;
import com.automation.core.config.Platform;
import com.automation.core.driver.DriverManager;
import com.automation.core.pages.ElementRef;
import io.appium.java_client.HidesKeyboard;
import java.time.Duration;
import java.util.List;
import java.util.Optional;
import java.util.function.Supplier;
import org.openqa.selenium.By;
import org.openqa.selenium.HasCapabilities;
import org.openqa.selenium.Keys;
import org.openqa.selenium.StaleElementReferenceException;
import org.openqa.selenium.WebDriver;
import org.openqa.selenium.WebDriverException;
import org.openqa.selenium.WebElement;
import org.openqa.selenium.interactions.Actions;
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
                    // Flutter text fields take text from outside only while they have the focus
                    // (found in the first live Android run): tap first, then clear and type.
                    el.click();
                    el.clear();
                }
            } catch (StaleElementReferenceException e) {
                throw e;
            } catch (WebDriverException e) {
                log.debug("{} cannot be cleared: {}", element.label(), e.getMessage());
            }
            el.sendKeys(text);
            if (platform() != Platform.WEB) {
                hideKeyboard();
            }
            return Boolean.TRUE;
        }, () -> "Cannot type into " + describe(element) + ": not visible");
    }

    /**
     * Mobile: closes the on-screen keyboard after typing, as a user would, so the fields and
     * buttons it covered are on screen again (a Flutter app leaves off-screen widgets out of the
     * accessibility tree, so a covered field cannot be found). No keyboard shown: nothing to do.
     */
    private static void hideKeyboard() {
        if (DriverManager.get() instanceof HidesKeyboard keyboard) {
            try {
                keyboard.hideKeyboard();
            } catch (WebDriverException e) {
                log.debug("no keyboard to hide: {}", e.getMessage());
            }
        }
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

    /**
     * Waits until no element matching {@code element} is visible: passes at once when none exists or
     * all matches are hidden, otherwise waits up to {@code timeout} for it to disappear. A locator
     * without a value still fails (a placeholder must never pass as "not visible").
     */
    public static void waitNotVisible(ElementRef element, Duration timeout) {
        By by = element.by(platform());
        waitNoneVisible(() -> DriverManager.get().findElements(by), timeout,
                () -> describe(element) + " is still visible");
    }

    /**
     * The polling behind {@link #waitNotVisible}; package-private for unit tests with fake elements.
     * A stale match (the screen changed while checking) is looked up again on the next poll, so a
     * re-rendered element that is still shown is not mistaken for a removed one.
     */
    static void waitNoneVisible(Supplier<List<WebElement>> finder, Duration timeout, Supplier<String> failure) {
        Waits.until(timeout, () -> {
            for (WebElement el : finder.get()) {
                if (el.isDisplayed()) {
                    return Boolean.FALSE;
                }
            }
            return Boolean.TRUE;
        }, failure);
    }

    /**
     * Web: presses {@code key} (with its modifiers held) on whatever has the keyboard focus, like a
     * user would, without choosing an element first.
     */
    public static void press(KeyPress key) {
        log.info("Press {}", key.describe());
        Actions actions = new Actions(DriverManager.get());
        for (Keys modifier : key.modifiers()) {
            actions = actions.keyDown(modifier);
        }
        actions = actions.sendKeys(key.key());
        for (int i = key.modifiers().size() - 1; i >= 0; i--) {
            actions = actions.keyUp(key.modifiers().get(i));
        }
        actions.perform();
    }

    /** Web: waits up to {@code timeout} until an element matching {@code element} has the keyboard focus. */
    public static void waitFocused(ElementRef element, Duration timeout) {
        By by = element.by(platform());
        WebDriver driver = DriverManager.get();
        Waits.until(timeout, () -> {
            WebElement active = driver.switchTo().activeElement();
            return driver.findElements(by).stream().anyMatch(el -> el.equals(active));
        }, () -> describe(element) + " does not have the keyboard focus; the focus is on " + describeFocused(driver));
    }

    /** {@code <a id="x" data-testid="y" aria-label="z">}, for failure messages. */
    private static String describeFocused(WebDriver driver) {
        try {
            WebElement active = driver.switchTo().activeElement();
            StringBuilder sb = new StringBuilder("<").append(active.getTagName());
            for (String attribute : List.of("id", "data-testid", "aria-label", "href", "name")) {
                String value = active.getDomAttribute(attribute);
                if (value != null && !value.isEmpty()) {
                    sb.append(' ').append(attribute).append("=\"").append(value).append('"');
                }
            }
            return sb.append('>').toString();
        } catch (WebDriverException e) {
            return "an element that cannot be described (" + e.getClass().getSimpleName() + ")";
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
