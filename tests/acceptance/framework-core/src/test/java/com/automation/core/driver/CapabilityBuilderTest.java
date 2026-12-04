package com.automation.core.driver;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import com.automation.core.config.ConfigException;
import com.automation.core.config.FrameworkConfig;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Properties;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

class CapabilityBuilderTest {

    @TempDir
    Path root;

    private final Properties sys = new Properties();

    @BeforeEach
    void setUp() throws IOException {
        write("config/framework.properties", """
                platform=android
                android.device=emu
                ios.device=sim
                capability.newCommandTimeout=300
                capability.noReset=true
                """);
        write("config/devices/emu.properties", """
                platform=android
                capability.platformName=Android
                capability.automationName=UiAutomator2
                capability.platformVersion=14
                capability.udid=12345678
                """);
        write("config/devices/sim.properties", """
                platform=ios
                capability.platformName=iOS
                capability.automationName=XCUITest
                """);
    }

    @Test
    void convertsTypesAndAddsVendorPrefix() {
        Map<String, Object> caps = CapabilityBuilder.build(load()).asMap();

        assertThat(String.valueOf(caps.get("platformName"))).isEqualToIgnoringCase("android");
        assertThat(caps)
                .containsEntry("appium:automationName", "UiAutomator2")
                .containsEntry("appium:newCommandTimeout", 300)
                .containsEntry("appium:noReset", true)
                .containsEntry("appium:platformVersion", "14")
                .containsEntry("appium:udid", "12345678");
    }

    @Test
    void quotedValueStaysText() {
        assertThat(CapabilityBuilder.convert("customFlag", "\"true\"")).isEqualTo("true");
        assertThat(CapabilityBuilder.convert("customNumber", "42")).isEqualTo(42);
        assertThat(CapabilityBuilder.convert("big", "9999999999")).isEqualTo(9999999999L);
    }

    @Test
    void appPathIsResolvedAgainstRoot() throws IOException {
        write("apps/demo.apk", "fake");
        sys.setProperty("android.capability.app", "apps/demo.apk");

        Object app = CapabilityBuilder.build(load()).asMap().get("appium:app");

        assertThat(app).isEqualTo(root.toRealPath().resolve("apps/demo.apk").toString());
    }

    @Test
    void missingAppFileFailsWithPath() {
        sys.setProperty("android.capability.app", "apps/missing.apk");

        assertThatThrownBy(() -> CapabilityBuilder.build(load()))
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("missing.apk")
                .hasMessageContaining("android.capability.app");
    }

    @Test
    void remoteAppUrlIsKept() {
        sys.setProperty("capability.app", "https://example.com/app.apk");
        assertThat(CapabilityBuilder.build(load()).asMap()).containsEntry("appium:app", "https://example.com/app.apk");
    }

    @Test
    void iosUsesXcuiTestOptions() {
        sys.setProperty("platform", "ios");
        Map<String, Object> caps = CapabilityBuilder.build(load()).asMap();
        assertThat(String.valueOf(caps.get("platformName"))).isEqualToIgnoringCase("ios");
        assertThat(caps).containsEntry("appium:automationName", "XCUITest");
    }

    private FrameworkConfig load() {
        return FrameworkConfig.load(sys, Map.of(), root);
    }

    private void write(String relative, String content) throws IOException {
        Path file = root.resolve(relative);
        Files.createDirectories(file.getParent());
        Files.writeString(file, content);
    }
}
