package com.automation.core.actions;

import java.time.Duration;
import java.util.function.Supplier;
import org.openqa.selenium.ElementNotInteractableException;
import org.openqa.selenium.NotFoundException;
import org.openqa.selenium.StaleElementReferenceException;

/**
 * Minimal polling wait. Appium java-client 11 no longer ships Selenium's {@code WebDriverWait},
 * and this keeps the framework free of an extra Selenium dependency.
 */
public final class Waits {

    private static final Duration POLL = Duration.ofMillis(250);

    private Waits() {}

    /**
     * Calls {@code condition} until it returns something other than {@code null} or {@code false},
     * ignoring "not found / stale / not interactable yet" errors. Always tries at least once, so
     * a zero timeout means "check right now".
     */
    public static <T> T until(Duration timeout, Supplier<T> condition, Supplier<String> failureMessage) {
        long deadline = System.nanoTime() + Math.max(0, timeout.toNanos());
        RuntimeException last = null;
        while (true) {
            try {
                T value = condition.get();
                if (value != null && !Boolean.FALSE.equals(value)) {
                    return value;
                }
            } catch (NotFoundException | StaleElementReferenceException | ElementNotInteractableException e) {
                last = e;
            }
            if (System.nanoTime() >= deadline) {
                throw new ActionTimeoutException(failureMessage.get() + " (waited " + timeout.toSeconds() + "s)", last);
            }
            try {
                Thread.sleep(POLL.toMillis());
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
                throw new ActionTimeoutException(failureMessage.get() + " (interrupted)", e);
            }
        }
    }
}
