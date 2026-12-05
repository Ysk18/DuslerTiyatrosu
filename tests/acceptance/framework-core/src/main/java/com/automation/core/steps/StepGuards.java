package com.automation.core.steps;

import com.automation.core.config.ConfigManager;
import com.automation.core.config.Platform;
import com.automation.core.pages.PageException;

/** Checks shared by step classes. */
final class StepGuards {

    private StepGuards() {}

    /** Fails a web-only step on Android/iOS with a hint to tag the scenario. */
    static void requireWeb(String step) {
        requireWeb(ConfigManager.get().platform(), step);
    }

    static void requireWeb(Platform platform, String step) {
        if (platform.isMobile()) {
            throw new PageException("'" + step + "' only works on web (platform=web); the current platform is "
                    + platform.key() + ". Tag web-only scenarios, e.g. @web, and filter with -Dcucumber.filter.tags.");
        }
    }
}
