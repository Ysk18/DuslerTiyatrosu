package com.automation.core.pages;

import com.automation.core.config.Platform;
import io.appium.java_client.AppiumBy;
import java.util.EnumMap;
import java.util.EnumSet;
import java.util.Map;
import java.util.Objects;
import java.util.Set;
import java.util.stream.Collectors;
import org.openqa.selenium.By;

/**
 * How to find one element, independent of Appium/Selenium until the moment it is used.
 *
 * <p>Page classes declare locators as constants. Per-platform overrides cover elements whose ids
 * differ:
 *
 * <pre>{@code
 * public static final Locator LOGIN_BUTTON = Locator.testId("login_button");      // web, Android, iOS
 * public static final Locator TITLE = Locator.accessibilityId("title")
 *         .ios(Locator.iosPredicate("label == 'Welcome'"))
 *         .web(Locator.css("h1.title"));
 * }</pre>
 *
 * <p>An empty value ({@code Locator.accessibilityId("")}) is a valid placeholder: the framework
 * reports "no value yet" instead of sending an empty locator to the driver. Instances are immutable.
 */
public final class Locator {

    /** HTML attribute that {@link #testId(String)} matches on web. */
    public static final String WEB_TEST_ID_ATTRIBUTE = "data-testid";

    public enum Strategy {
        ACCESSIBILITY_ID("accessibilityId", EnumSet.of(Platform.ANDROID, Platform.IOS)),
        TEST_ID("testId", EnumSet.allOf(Platform.class)),
        ID("id", EnumSet.allOf(Platform.class)),
        XPATH("xpath", EnumSet.allOf(Platform.class)),
        CLASS_NAME("className", EnumSet.allOf(Platform.class)),
        CSS("css", EnumSet.of(Platform.WEB)),
        ANDROID_UIAUTOMATOR("androidUiAutomator", EnumSet.of(Platform.ANDROID)),
        IOS_PREDICATE("iosPredicate", EnumSet.of(Platform.IOS)),
        IOS_CLASS_CHAIN("iosClassChain", EnumSet.of(Platform.IOS));

        private final String label;
        private final Set<Platform> platforms;

        Strategy(String label, Set<Platform> platforms) {
            this.label = label;
            this.platforms = platforms;
        }

        public boolean worksOn(Platform platform) {
            return platforms.contains(platform);
        }
    }

    private final Strategy strategy;
    private final String value;
    private final Map<Platform, Locator> overrides;

    private Locator(Strategy strategy, String value, Map<Platform, Locator> overrides) {
        this.strategy = Objects.requireNonNull(strategy);
        this.value = value == null ? "" : value;
        this.overrides = overrides;
    }

    private static Locator of(Strategy strategy, String value) {
        return new Locator(strategy, value, Map.of());
    }

    // ------------------------------------------------------------------ factories

    /** Android: content-desc. iOS: accessibilityIdentifier / name. Not available on web. */
    public static Locator accessibilityId(String value) {
        return of(Strategy.ACCESSIBILITY_ID, value);
    }

    /**
     * The test id the app sets on the element, the same value on every platform:
     * web {@code data-testid="x"}, Android resource-id {@code x} (exact match; e.g. React Native
     * {@code testID}, Flutter {@code Semantics(identifier:)}), iOS accessibilityIdentifier.
     */
    public static Locator testId(String value) {
        return of(Strategy.TEST_ID, value);
    }

    /** Android: resource-id (e.g. {@code com.app:id/login}). iOS: name. Web: the HTML {@code id}. */
    public static Locator id(String value) {
        return of(Strategy.ID, value);
    }

    /** Last resort: slow and fragile. */
    public static Locator xpath(String value) {
        return of(Strategy.XPATH, value);
    }

    /** Mobile: the native class (e.g. {@code android.widget.Button}). Web: one CSS class name. */
    public static Locator className(String value) {
        return of(Strategy.CLASS_NAME, value);
    }

    /** Web only: a CSS selector, e.g. {@code form button[type=submit]}. */
    public static Locator css(String value) {
        return of(Strategy.CSS, value);
    }

    /** Android only, e.g. {@code new UiSelector().text("Login")}. */
    public static Locator androidUiAutomator(String value) {
        return of(Strategy.ANDROID_UIAUTOMATOR, value);
    }

    /** iOS only, e.g. {@code label == 'Login'}. */
    public static Locator iosPredicate(String value) {
        return of(Strategy.IOS_PREDICATE, value);
    }

    /** iOS only, e.g. {@code **}{@code /XCUIElementTypeButton[`label == 'Login'`]}. */
    public static Locator iosClassChain(String value) {
        return of(Strategy.IOS_CLASS_CHAIN, value);
    }

    // ------------------------------------------------------------------ overrides

    /** Use {@code other} when running on Android. */
    public Locator android(Locator other) {
        return withOverride(Platform.ANDROID, other);
    }

    /** Use {@code other} when running on iOS. */
    public Locator ios(Locator other) {
        return withOverride(Platform.IOS, other);
    }

    /** Use {@code other} when running in a browser. */
    public Locator web(Locator other) {
        return withOverride(Platform.WEB, other);
    }

    private Locator withOverride(Platform platform, Locator other) {
        Map<Platform, Locator> copy = new EnumMap<>(Platform.class);
        copy.putAll(overrides);
        copy.put(platform, plain(other));
        return new Locator(strategy, value, Map.copyOf(copy));
    }

    // ------------------------------------------------------------------ use

    /** The locator that applies on {@code platform} (override if present, else the default). */
    public Locator on(Platform platform) {
        Locator override = overrides.get(platform);
        return override != null ? override : plain(this);
    }

    /** True if a non-empty value is defined for {@code platform}. */
    public boolean isAssigned(Platform platform) {
        return !on(platform).value.isBlank();
    }

    public Strategy strategy() {
        return strategy;
    }

    public String value() {
        return value;
    }

    /** Converts to the Appium (mobile) or Selenium (web) {@link By} for {@code platform}. */
    public By toBy(Platform platform) {
        Locator l = on(platform);
        if (l.value.isBlank()) {
            throw new IllegalStateException("Locator has no value for " + platform.key());
        }
        if (!l.strategy.worksOn(platform)) {
            String works = l.strategy.platforms.stream().map(Platform::key).collect(Collectors.joining(", "));
            String hint = platform == Platform.WEB ? " (e.g. Locator.testId(...) or Locator.css(...))" : "";
            throw new IllegalStateException(l.strategy.label + " locators only work on " + works
                    + "; add ." + platform.key() + "(...) with a " + platform.key() + " locator" + hint);
        }
        return platform == Platform.WEB ? webBy(l) : mobileBy(l, platform);
    }

    private static By mobileBy(Locator l, Platform platform) {
        return switch (l.strategy) {
            case ACCESSIBILITY_ID -> AppiumBy.accessibilityId(l.value);
            case TEST_ID -> platform == Platform.ANDROID
                    ? AppiumBy.androidUIAutomator("new UiSelector().resourceId(\"" + javaString(l.value) + "\")")
                    : AppiumBy.accessibilityId(l.value);
            case ID -> AppiumBy.id(l.value);
            case XPATH -> AppiumBy.xpath(l.value);
            case CLASS_NAME -> AppiumBy.className(l.value);
            case ANDROID_UIAUTOMATOR -> AppiumBy.androidUIAutomator(l.value);
            case IOS_PREDICATE -> AppiumBy.iOSNsPredicateString(l.value);
            case IOS_CLASS_CHAIN -> AppiumBy.iOSClassChain(l.value);
            case CSS -> throw new IllegalStateException("css locators only work on web");
        };
    }

    private static By webBy(Locator l) {
        return switch (l.strategy) {
            case TEST_ID -> By.cssSelector("[" + WEB_TEST_ID_ATTRIBUTE + "=\"" + cssString(l.value) + "\"]");
            case ID -> By.id(l.value);
            case XPATH -> By.xpath(l.value);
            case CLASS_NAME -> By.className(l.value);
            case CSS -> By.cssSelector(l.value);
            default -> throw new IllegalStateException(l.strategy.label + " locators do not work on web");
        };
    }

    /** Escapes a value for a double-quoted CSS attribute string. */
    private static String cssString(String s) {
        return s.replace("\\", "\\\\").replace("\"", "\\\"");
    }

    /** Escapes a value for a double-quoted Java string inside a UiSelector expression. */
    private static String javaString(String s) {
        return s.replace("\\", "\\\\").replace("\"", "\\\"");
    }

    /** Short description for logs and error messages, e.g. {@code accessibilityId("login")}. */
    public String describe(Platform platform) {
        Locator l = on(platform);
        return l.strategy.label + "(\"" + l.value + "\")";
    }

    @Override
    public String toString() {
        StringBuilder sb = new StringBuilder(strategy.label).append("(\"").append(value).append("\")");
        for (Platform p : Platform.values()) {
            Locator o = overrides.get(p);
            if (o != null) {
                sb.append(' ').append(p.key()).append('=').append(o);
            }
        }
        return sb.toString();
    }

    private static Locator plain(Locator l) {
        Objects.requireNonNull(l, "override locator");
        return l.overrides.isEmpty() ? l : of(l.strategy, l.value);
    }
}
