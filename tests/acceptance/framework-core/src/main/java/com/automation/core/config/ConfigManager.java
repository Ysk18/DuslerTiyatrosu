package com.automation.core.config;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/** Holds the shared {@link FrameworkConfig}, loaded once on first use. */
public final class ConfigManager {

    private static final Logger log = LoggerFactory.getLogger(ConfigManager.class);
    private static volatile FrameworkConfig current;

    private ConfigManager() {}

    public static FrameworkConfig get() {
        FrameworkConfig config = current;
        if (config == null) {
            synchronized (ConfigManager.class) {
                config = current;
                if (config == null) {
                    config = FrameworkConfig.load();
                    log.info("{}", config.describe());
                    current = config;
                }
            }
        }
        return config;
    }

    /** Forces the next {@link #get()} to load the configuration again. */
    public static synchronized void reset() {
        current = null;
    }
}
