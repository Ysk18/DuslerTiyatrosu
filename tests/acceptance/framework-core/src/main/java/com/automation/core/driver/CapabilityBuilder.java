package com.automation.core.driver;

import com.automation.core.config.ConfigException;
import com.automation.core.config.FrameworkConfig;
import io.appium.java_client.android.options.UiAutomator2Options;
import io.appium.java_client.ios.options.XCUITestOptions;
import io.appium.java_client.remote.options.BaseOptions;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Set;
import java.util.regex.Pattern;

/**
 * Turns the {@code capability.*} entries of {@link FrameworkConfig} into Appium options.
 *
 * <ul>
 *   <li>{@code true}/{@code false} become booleans and whole numbers become numbers, except for
 *       keys that are always text (see {@link #ALWAYS_TEXT}). Wrap a value in double quotes to
 *       force text.</li>
 *   <li>{@code app} is resolved against the repository root and must exist, unless it is a URL.</li>
 *   <li>The {@code appium:} vendor prefix is added by Appium's {@link BaseOptions}.</li>
 * </ul>
 */
public final class CapabilityBuilder {

    /** Capabilities whose values must stay text even when they look like numbers. */
    static final Set<String> ALWAYS_TEXT = Set.of(
            "platformVersion", "udid", "deviceName", "avd", "appPackage", "appActivity",
            "appWaitActivity", "bundleId", "xcodeOrgId", "xcodeSigningId", "updatedWDABundleId");

    private static final Pattern INTEGER = Pattern.compile("-?\\d{1,18}");

    private CapabilityBuilder() {}

    public static BaseOptions<?> build(FrameworkConfig config) {
        BaseOptions<?> options = switch (config.platform()) {
            case ANDROID -> new UiAutomator2Options();
            case IOS -> new XCUITestOptions();
            case WEB -> throw new IllegalStateException("Web sessions use WebOptionsBuilder, not Appium capabilities");
        };
        for (Map.Entry<String, String> e : config.capabilities().entrySet()) {
            String name = e.getKey();
            Object value = "app".equals(name) ? resolveApp(config, e.getValue()) : convert(name, e.getValue());
            options.setCapability(name, value);
        }
        return options;
    }

    static Object convert(String name, String raw) {
        String v = raw.trim();
        if (v.length() >= 2 && v.startsWith("\"") && v.endsWith("\"")) {
            return v.substring(1, v.length() - 1);
        }
        if (ALWAYS_TEXT.contains(name)) {
            return v;
        }
        if (v.equalsIgnoreCase("true") || v.equalsIgnoreCase("false")) {
            return Boolean.parseBoolean(v);
        }
        if (INTEGER.matcher(v).matches()) {
            long n = Long.parseLong(v);
            return (n >= Integer.MIN_VALUE && n <= Integer.MAX_VALUE) ? (Object) (int) n : (Object) n;
        }
        return v;
    }

    private static String resolveApp(FrameworkConfig config, String value) {
        if (value.contains("://")) {
            return value;
        }
        Path app = config.paths().resolve(value);
        if (!Files.exists(app)) {
            String key = config.platform().key() + ".capability.app";
            throw new ConfigException("App file not found: " + app + " (from " + sourceOfApp(config)
                    + "). Put the app there, or point '" + key + "' at the right file.");
        }
        return app.toString();
    }

    private static String sourceOfApp(FrameworkConfig config) {
        String specific = config.platform().key() + "." + FrameworkConfig.CAPABILITY_PREFIX + "app";
        String source = config.sourceOf(specific);
        return "not set".equals(source) ? config.sourceOf(FrameworkConfig.CAPABILITY_PREFIX + "app") : source;
    }
}
