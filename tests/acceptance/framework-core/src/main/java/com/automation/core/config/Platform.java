package com.automation.core.config;

import java.util.Arrays;
import java.util.Locale;
import java.util.stream.Collectors;

/** Platforms the framework can drive: native apps through Appium, browsers through Selenium. */
public enum Platform {
    ANDROID,
    IOS,
    WEB;

    /** Parses "android" / "ios" / "web" (case-insensitive). */
    public static Platform from(String value) {
        if (value != null) {
            for (Platform p : values()) {
                if (p.name().equalsIgnoreCase(value.trim())) {
                    return p;
                }
            }
        }
        throw new ConfigException("Unknown platform '" + value + "'. Supported: " + supported());
    }

    /** {@code "android, ios, web"}. */
    public static String supported() {
        return Arrays.stream(values()).map(Platform::key).collect(Collectors.joining(", "));
    }

    /** Lower-case name used in config keys, e.g. {@code android.device}. */
    public String key() {
        return name().toLowerCase(Locale.ROOT);
    }

    /** True for platforms driven through Appium (Android, iOS). */
    public boolean isMobile() {
        return this != WEB;
    }
}
