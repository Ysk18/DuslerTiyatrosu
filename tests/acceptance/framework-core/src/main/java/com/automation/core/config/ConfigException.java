package com.automation.core.config;

/** Thrown when configuration is missing, invalid or contradictory. Messages say how to fix it. */
public class ConfigException extends RuntimeException {

    public ConfigException(String message) {
        super(message);
    }

    public ConfigException(String message, Throwable cause) {
        super(message, cause);
    }
}
