package com.automation.projects.solaris.hooks;

import com.automation.core.config.ConfigManager;
import com.automation.core.config.Platform;
import io.cucumber.java.Before;
import io.cucumber.java.Scenario;
import java.util.Arrays;
import java.util.Collection;
import org.opentest4j.TestAbortedException;

/**
 * Skips a scenario that is tagged for other platforms only, so a plain run on one platform never
 * fails on screens of another ("@web" scenarios on Android, the mobile Welcome screen in Chrome).
 * A scenario without any platform tag runs everywhere.
 *
 * <p>Runs before the framework's hook (order 0), so no browser or app is started for it.
 */
public class PlatformTagHook {

    @Before(order = -10)
    public void skipOtherPlatforms(Scenario scenario) {
        Collection<String> tags = scenario.getSourceTagNames();
        boolean tagged = Arrays.stream(Platform.values()).anyMatch(p -> tags.contains("@" + p.key()));
        Platform current = ConfigManager.get().platform();
        if (tagged && !tags.contains("@" + current.key())) {
            throw new TestAbortedException("not tagged @" + current.key() + ": skipped on this platform");
        }
    }
}
