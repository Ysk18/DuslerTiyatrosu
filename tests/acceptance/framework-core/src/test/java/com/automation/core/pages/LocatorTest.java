package com.automation.core.pages;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import com.automation.core.config.Platform;
import io.appium.java_client.AppiumBy;
import org.junit.jupiter.api.Test;

class LocatorTest {

    @Test
    void accessibilityIdWorksOnBothPlatforms() {
        Locator l = Locator.accessibilityId("login");

        assertThat(l.toBy(Platform.ANDROID)).isEqualTo(AppiumBy.accessibilityId("login"));
        assertThat(l.toBy(Platform.IOS)).isEqualTo(AppiumBy.accessibilityId("login"));
    }

    @Test
    void platformOverrideIsUsedOnlyOnThatPlatform() {
        Locator l = Locator.accessibilityId("title").ios(Locator.iosPredicate("label == 'Hi'"));

        assertThat(l.toBy(Platform.ANDROID)).isEqualTo(AppiumBy.accessibilityId("title"));
        assertThat(l.toBy(Platform.IOS)).isEqualTo(AppiumBy.iOSNsPredicateString("label == 'Hi'"));
        assertThat(l.describe(Platform.IOS)).isEqualTo("iosPredicate(\"label == 'Hi'\")");
    }

    @Test
    void emptyValueIsAPlaceholder() {
        Locator l = Locator.accessibilityId("");

        assertThat(l.isAssigned(Platform.ANDROID)).isFalse();
        assertThatThrownBy(() -> l.toBy(Platform.ANDROID)).hasMessageContaining("no value");
    }

    @Test
    void placeholderCanBeFilledForOnePlatform() {
        Locator l = Locator.accessibilityId("").android(Locator.id("com.app:id/login"));

        assertThat(l.isAssigned(Platform.ANDROID)).isTrue();
        assertThat(l.isAssigned(Platform.IOS)).isFalse();
        assertThat(l.toBy(Platform.ANDROID)).isEqualTo(AppiumBy.id("com.app:id/login"));
    }

    @Test
    void platformOnlyStrategyOnWrongPlatformFails() {
        Locator l = Locator.androidUiAutomator("new UiSelector().text(\"OK\")");

        assertThatThrownBy(() -> l.toBy(Platform.IOS))
                .hasMessageContaining("only work on android")
                .hasMessageContaining(".ios(");
    }

    @Test
    void locatorsAreImmutable() {
        Locator base = Locator.accessibilityId("a");
        Locator withOverride = base.ios(Locator.accessibilityId("b"));

        assertThat(base.toBy(Platform.IOS)).isEqualTo(AppiumBy.accessibilityId("a"));
        assertThat(withOverride.toBy(Platform.IOS)).isEqualTo(AppiumBy.accessibilityId("b"));
    }
}
