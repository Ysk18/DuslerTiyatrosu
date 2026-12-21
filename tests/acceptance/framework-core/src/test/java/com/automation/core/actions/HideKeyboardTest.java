package com.automation.core.actions;

import static org.assertj.core.api.Assertions.assertThat;

import io.appium.java_client.HasOnScreenKeyboard;
import io.appium.java_client.HidesKeyboard;
import io.appium.java_client.android.nativekey.KeyEvent;
import io.appium.java_client.android.nativekey.PressesKey;
import java.lang.reflect.Proxy;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicBoolean;
import org.junit.jupiter.api.Test;
import org.openqa.selenium.WebDriver;

/**
 * Closing the on-screen keyboard after typing, with fake drivers instead of a device. Appium's
 * Android hideKeyboard sends Escape first, and a Flutter bottom sheet or dialog closes on Escape
 * (found in the Android run of the rebuilt app: the delete-account sheet closed before Delete
 * could be tapped), so Android presses Back, which closes only the keyboard.
 */
class HideKeyboardTest {

    @Test
    void androidPressesBackWhileTheKeyboardIsShown() {
        List<String> calls = new ArrayList<>();
        AtomicBoolean shown = new AtomicBoolean(true);
        Object driver = driver(calls, shown, WebDriver.class, PressesKey.class, HasOnScreenKeyboard.class,
                HidesKeyboard.class);

        ElementActions.hideKeyboard(driver);

        assertThat(calls).contains("pressKey 4").doesNotContain("hideKeyboard");
        assertThat(shown).isFalse();
    }

    @Test
    void androidPressesNothingWithoutAKeyboard() {
        List<String> calls = new ArrayList<>();
        Object driver = driver(calls, new AtomicBoolean(false), WebDriver.class, PressesKey.class,
                HasOnScreenKeyboard.class, HidesKeyboard.class);

        ElementActions.hideKeyboard(driver);

        assertThat(calls).containsOnly("isKeyboardShown");
    }

    @Test
    void iosStillAsksAppiumToHideIt() {
        List<String> calls = new ArrayList<>();
        Object driver = driver(calls, new AtomicBoolean(true), WebDriver.class, HasOnScreenKeyboard.class,
                HidesKeyboard.class);

        ElementActions.hideKeyboard(driver);

        assertThat(calls).containsExactly("hideKeyboard");
    }

    /** A driver of the given interfaces; Back hides the keyboard, as on a phone. */
    private static Object driver(List<String> calls, AtomicBoolean shown, Class<?>... interfaces) {
        return Proxy.newProxyInstance(HideKeyboardTest.class.getClassLoader(), interfaces,
                (proxy, method, args) -> switch (method.getName()) {
                    case "isKeyboardShown" -> {
                        calls.add("isKeyboardShown");
                        yield shown.get();
                    }
                    case "pressKey" -> {
                        Object code = ((KeyEvent) args[0]).build().get("keycode");
                        calls.add("pressKey " + code);
                        if (Integer.valueOf(4).equals(code)) {
                            shown.set(false);
                        }
                        yield null;
                    }
                    case "hideKeyboard" -> {
                        calls.add("hideKeyboard");
                        shown.set(false);
                        yield null;
                    }
                    case "toString" -> "fake driver";
                    case "hashCode" -> System.identityHashCode(proxy);
                    case "equals" -> proxy == args[0];
                    default -> throw new UnsupportedOperationException(method.getName());
                });
    }
}
