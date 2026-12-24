package com.automation.core.actions;

import com.automation.core.config.ConfigManager;
import com.automation.core.config.Platform;
import com.automation.core.driver.DriverManager;
import com.automation.core.pages.ElementRef;
import io.appium.java_client.HasOnScreenKeyboard;
import io.appium.java_client.HidesKeyboard;
import io.appium.java_client.android.nativekey.AndroidKey;
import io.appium.java_client.android.nativekey.KeyEvent;
import io.appium.java_client.android.nativekey.PressesKey;
import java.time.Duration;
import java.util.List;
import java.util.Optional;
import java.util.function.BooleanSupplier;
import java.util.function.Predicate;
import java.util.function.Supplier;
import org.openqa.selenium.By;
import org.openqa.selenium.Dimension;
import org.openqa.selenium.HasCapabilities;
import org.openqa.selenium.JavascriptExecutor;
import org.openqa.selenium.Keys;
import org.openqa.selenium.StaleElementReferenceException;
import org.openqa.selenium.WebDriver;
import org.openqa.selenium.WebDriverException;
import org.openqa.selenium.WebElement;
import org.openqa.selenium.interactions.Actions;
import org.openqa.selenium.interactions.Interactive;
import org.openqa.selenium.interactions.Pause;
import org.openqa.selenium.interactions.PointerInput;
import org.openqa.selenium.interactions.Sequence;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * Element interactions with built-in waiting. Every action waits up to {@code timeout.explicit}
 * seconds for the element to be visible (and enabled, for taps), so steps never need sleeps.
 */
public final class ElementActions {

    private static final Logger log = LoggerFactory.getLogger(ElementActions.class);

    /** How many swipes "I scroll to" makes towards the end of a screen. */
    private static final int SCROLL_SWIPES = 8;

    /** How long a closing keyboard may take to go. */
    private static final Duration KEYBOARD_CLOSE = Duration.ofSeconds(2);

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
        hideKeyboard(DriverManager.get());
    }

    /**
     * Android presses Back while the keyboard is shown, which closes only the keyboard. Appium's
     * own hideKeyboard sends Escape first, and a Flutter bottom sheet or dialog closes on Escape
     * (found in the Android run of the rebuilt app: the delete-account sheet closed before its
     * Delete button could be tapped). iOS has no Back key: Appium hides the keyboard there.
     */
    static void hideKeyboard(Object driver) {
        try {
            if (driver instanceof PressesKey keys && driver instanceof HasOnScreenKeyboard keyboard) {
                if (!keyboard.isKeyboardShown()) {
                    return;
                }
                keys.pressKey(new KeyEvent(AndroidKey.BACK));
                try {
                    Waits.until(KEYBOARD_CLOSE, () -> !keyboard.isKeyboardShown(), () -> "keyboard still shown");
                } catch (ActionTimeoutException e) {
                    log.debug("the keyboard is still shown: {}", e.getMessage());
                }
            } else if (driver instanceof HidesKeyboard keyboard) {
                keyboard.hideKeyboard();
            }
        } catch (WebDriverException e) {
            log.debug("no keyboard to hide: {}", e.getMessage());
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
     * Scrolls until {@code element} is on screen. Mobile: a Flutter (or native) list leaves the rows
     * outside the screen out of what Appium sees, so this swipes towards the end of the screen,
     * then back towards its start, up to {@value #SCROLL_SWIPES} swipes each way, stopping at an
     * end. Web: scrolls the element into the middle of the window.
     */
    public static void scrollTo(ElementRef element) {
        By by = element.by(platform());
        WebDriver driver = DriverManager.get();
        if (platform() == Platform.WEB) {
            WebElement el = Waits.until(defaultTimeout(), () -> driver.findElements(by).stream().findFirst().orElse(null),
                    () -> describe(element) + " is not on the page");
            ((JavascriptExecutor) driver).executeScript("arguments[0].scrollIntoView({block: 'center'})", el);
            return;
        }
        log.info("Scroll to {}", element.label());
        if (!scrollUntil(() -> firstVisible(by) != null, towardsEnd -> swipe(driver, towardsEnd), SCROLL_SWIPES)) {
            throw new ActionTimeoutException("Cannot scroll to " + describe(element) + ": not on the screen after "
                    + "scrolling to both of its ends", null);
        }
    }

    /**
     * The search behind {@link #scrollTo}; package-private for unit tests with a fake screen.
     * {@code swipe} answers whether the screen moved: when it did not, that end is reached. Towards
     * the start it may swipe twice as often, past the swipes made towards the end.
     */
    static boolean scrollUntil(BooleanSupplier shown, Predicate<Boolean> swipe, int maxSwipes) {
        if (shown.getAsBoolean()) {
            return true;
        }
        for (boolean towardsEnd : new boolean[] {true, false}) {
            int limit = towardsEnd ? maxSwipes : 2 * maxSwipes;
            for (int i = 0; i < limit; i++) {
                if (!swipe.test(towardsEnd)) {
                    break;
                }
                if (shown.getAsBoolean()) {
                    return true;
                }
            }
        }
        return false;
    }

    /**
     * One slow swipe over a third of the screen, in its middle; it rests before lifting the finger,
     * so the list does not fling past the element. Answers whether the screen changed.
     */
    private static boolean swipe(WebDriver driver, boolean towardsEnd) {
        String before = driver.getPageSource();
        Dimension size = driver.manage().window().getSize();
        int x = size.getWidth() / 2;
        int low = (int) (size.getHeight() * 0.70);
        int high = (int) (size.getHeight() * 0.35);
        PointerInput finger = new PointerInput(PointerInput.Kind.TOUCH, "finger");
        Sequence move = new Sequence(finger, 0)
                .addAction(finger.createPointerMove(Duration.ZERO, PointerInput.Origin.viewport(), x,
                        towardsEnd ? low : high))
                .addAction(finger.createPointerDown(PointerInput.MouseButton.LEFT.asArg()))
                .addAction(finger.createPointerMove(Duration.ofMillis(600), PointerInput.Origin.viewport(), x,
                        towardsEnd ? high : low))
                .addAction(new Pause(finger, Duration.ofMillis(300)))
                .addAction(finger.createPointerUp(PointerInput.MouseButton.LEFT.asArg()));
        ((Interactive) driver).perform(List.of(move));
        return !before.equals(driver.getPageSource());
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
