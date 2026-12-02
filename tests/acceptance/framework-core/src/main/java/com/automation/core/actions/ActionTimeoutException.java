package com.automation.core.actions;

/** An element did not reach the expected state in time. */
public class ActionTimeoutException extends RuntimeException {

    public ActionTimeoutException(String message, Throwable cause) {
        super(message, cause);
    }
}
