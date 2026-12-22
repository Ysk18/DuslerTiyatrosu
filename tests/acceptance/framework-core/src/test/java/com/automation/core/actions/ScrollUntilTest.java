package com.automation.core.actions;

import static org.assertj.core.api.Assertions.assertThat;

import java.util.ArrayList;
import java.util.List;
import org.junit.jupiter.api.Test;

/**
 * "I scroll to": swipes until the element is on screen, towards the end of the screen first,
 * then back towards its start, with a fake screen of positions instead of a device.
 */
class ScrollUntilTest {

    /** A screen that scrolls between 0 and {@code end}; the element is shown at {@code target}. */
    private static final class FakeScreen {
        final int end;
        final int target;
        int position;
        final List<String> swipes = new ArrayList<>();

        FakeScreen(int start, int end, int target) {
            this.position = start;
            this.end = end;
            this.target = target;
        }

        boolean shown() {
            return position == target;
        }

        boolean swipe(boolean towardsEnd) {
            swipes.add(towardsEnd ? "end" : "start");
            int next = Math.max(0, Math.min(end, position + (towardsEnd ? 1 : -1)));
            boolean moved = next != position;
            position = next;
            return moved;
        }
    }

    @Test
    void anElementOnScreenNeedsNoSwipe() {
        FakeScreen screen = new FakeScreen(0, 5, 0);
        assertThat(ElementActions.scrollUntil(screen::shown, screen::swipe, 8)).isTrue();
        assertThat(screen.swipes).isEmpty();
    }

    @Test
    void swipesTowardsTheEndFirst() {
        FakeScreen screen = new FakeScreen(0, 5, 3);
        assertThat(ElementActions.scrollUntil(screen::shown, screen::swipe, 8)).isTrue();
        assertThat(screen.swipes).containsExactly("end", "end", "end");
    }

    @Test
    void turnsBackAtTheEndForAnElementAbove() {
        FakeScreen screen = new FakeScreen(3, 5, 1);
        assertThat(ElementActions.scrollUntil(screen::shown, screen::swipe, 8)).isTrue();
        assertThat(screen.swipes).containsExactly("end", "end", "end", "start", "start", "start", "start");
    }

    @Test
    void anElementNowhereFailsAfterBothEnds() {
        FakeScreen screen = new FakeScreen(0, 2, 9);
        assertThat(ElementActions.scrollUntil(screen::shown, screen::swipe, 8)).isFalse();
        assertThat(screen.swipes).containsExactly("end", "end", "end", "start", "start", "start");
    }

    @Test
    void aLongScreenStopsAfterTheLimit() {
        FakeScreen screen = new FakeScreen(0, 100, 99);
        assertThat(ElementActions.scrollUntil(screen::shown, screen::swipe, 4)).isFalse();
        assertThat(screen.swipes.stream().filter("end"::equals)).hasSize(4);
    }
}
