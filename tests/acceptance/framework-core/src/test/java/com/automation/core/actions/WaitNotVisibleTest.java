package com.automation.core.actions;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import java.lang.reflect.Proxy;
import java.time.Duration;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.BooleanSupplier;
import org.junit.jupiter.api.Test;
import org.openqa.selenium.StaleElementReferenceException;
import org.openqa.selenium.WebElement;

/** The "should not be visible" polling, with fake elements instead of a browser. */
class WaitNotVisibleTest {

    private static final Duration SHORT = Duration.ofMillis(600);

    /**
     * "At once" means one look and no polling. The polls are counted, not timed: on a cold JVM the
     * first call also pays for class loading, which made a wall-clock limit fail (#222).
     */
    @Test
    void passesAtOnceWhenNothingMatches() {
        AtomicInteger polls = new AtomicInteger();
        ElementActions.waitNoneVisible(
                () -> {
                    polls.incrementAndGet();
                    return List.of();
                },
                SHORT, () -> "X is still visible");
        assertThat(polls.get()).isEqualTo(1);
    }

    @Test
    void passesWhenEveryMatchIsHidden() {
        ElementActions.waitNoneVisible(() -> List.of(element(() -> false), element(() -> false)), SHORT, () -> "x");
    }

    @Test
    void failsWhenAMatchStaysVisible() {
        assertThatThrownBy(() -> ElementActions.waitNoneVisible(
                        () -> List.of(element(() -> false), element(() -> true)), SHORT, () -> "X is still visible"))
                .isInstanceOf(ActionTimeoutException.class)
                .hasMessageStartingWith("X is still visible");
    }

    @Test
    void waitsForTheElementToDisappear() {
        AtomicInteger polls = new AtomicInteger();
        ElementActions.waitNoneVisible(
                () -> polls.incrementAndGet() < 3 ? List.of(element(() -> true)) : List.of(),
                Duration.ofSeconds(5), () -> "x");
        assertThat(polls.get()).isEqualTo(3);
    }

    @Test
    void aStaleMatchIsLookedUpAgain() {
        AtomicInteger polls = new AtomicInteger();
        WebElement stale = element(() -> {
            throw new StaleElementReferenceException("re-rendered");
        });
        assertThatThrownBy(() -> ElementActions.waitNoneVisible(
                        () -> polls.incrementAndGet() == 1 ? List.of(stale) : List.of(element(() -> true)),
                        SHORT, () -> "X is still visible"))
                .isInstanceOf(ActionTimeoutException.class);
        assertThat(polls.get()).isGreaterThan(1);
    }

    private static WebElement element(BooleanSupplier displayed) {
        return (WebElement) Proxy.newProxyInstance(WebElement.class.getClassLoader(), new Class<?>[] {WebElement.class},
                (proxy, method, args) -> switch (method.getName()) {
                    case "isDisplayed" -> displayed.getAsBoolean();
                    case "toString" -> "fake element";
                    case "hashCode" -> System.identityHashCode(proxy);
                    case "equals" -> proxy == args[0];
                    default -> throw new UnsupportedOperationException(method.getName());
                });
    }
}
