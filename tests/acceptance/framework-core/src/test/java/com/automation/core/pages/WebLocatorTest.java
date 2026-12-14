package com.automation.core.pages;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import com.automation.core.config.Platform;
import io.appium.java_client.AppiumBy;
import org.junit.jupiter.api.Test;
import org.openqa.selenium.By;

class WebLocatorTest {

    @Test
    void testIdWorksOnEveryPlatform() {
        Locator l = Locator.testId("login_button");

        assertThat(l.toBy(Platform.WEB)).isEqualTo(By.cssSelector("[data-testid=\"login_button\"]"));
        assertThat(l.toBy(Platform.ANDROID))
                .isEqualTo(AppiumBy.androidUIAutomator("new UiSelector().resourceId(\"login_button\")"));
        assertThat(l.toBy(Platform.IOS)).isEqualTo(AppiumBy.accessibilityId("login_button"));
        assertThat(l.describe(Platform.WEB)).isEqualTo("testId(\"login_button\")");
    }

    @Test
    void testIdQuotesAreEscaped() {
        Locator l = Locator.testId("a\"b\\c");

        assertThat(l.toBy(Platform.WEB)).isEqualTo(By.cssSelector("[data-testid=\"a\\\"b\\\\c\"]"));
        assertThat(l.toBy(Platform.ANDROID))
                .isEqualTo(AppiumBy.androidUIAutomator("new UiSelector().resourceId(\"a\\\"b\\\\c\")"));
    }

    @Test
    void cssIsWebOnly() {
        Locator l = Locator.css("form button[type=submit]");

        assertThat(l.toBy(Platform.WEB)).isEqualTo(By.cssSelector("form button[type=submit]"));
        assertThatThrownBy(() -> l.toBy(Platform.ANDROID))
                .hasMessageContaining("css locators only work on web")
                .hasMessageContaining(".android(");
    }

    @Test
    void accessibilityIdOnWebNeedsAnOverride() {
        Locator l = Locator.accessibilityId("login");

        assertThatThrownBy(() -> l.toBy(Platform.WEB))
                .hasMessageContaining("only work on android, ios")
                .hasMessageContaining(".web(")
                .hasMessageContaining("Locator.testId");
    }

    @Test
    void webOverrideIsUsedOnlyOnWeb() {
        Locator l = Locator.accessibilityId("title").web(Locator.css("h1")).ios(Locator.iosPredicate("label == 'Hi'"));

        assertThat(l.toBy(Platform.WEB)).isEqualTo(By.cssSelector("h1"));
        assertThat(l.toBy(Platform.ANDROID)).isEqualTo(AppiumBy.accessibilityId("title"));
        assertThat(l.toBy(Platform.IOS)).isEqualTo(AppiumBy.iOSNsPredicateString("label == 'Hi'"));
        assertThat(l.toString()).isEqualTo("accessibilityId(\"title\") ios=iosPredicate(\"label == 'Hi'\") web=css(\"h1\")");
    }

    @Test
    void sharedStrategiesUseSeleniumLocatorsOnWeb() {
        assertThat(Locator.id("email").toBy(Platform.WEB)).isEqualTo(By.id("email"));
        assertThat(Locator.xpath("//h1").toBy(Platform.WEB)).isEqualTo(By.xpath("//h1"));
        assertThat(Locator.className("btn").toBy(Platform.WEB)).isEqualTo(By.className("btn"));
    }

    @Test
    void placeholderCanBeFilledForWebOnly() {
        Locator l = Locator.accessibilityId("").web(Locator.testId("save"));

        assertThat(l.isAssigned(Platform.WEB)).isTrue();
        assertThat(l.isAssigned(Platform.ANDROID)).isFalse();
    }
}
