package com.automation.core.config;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;
import java.util.Properties;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

class FrameworkConfigTest {

    @TempDir
    Path root;

    private Properties sys;
    private Map<String, String> env;

    @BeforeEach
    void setUp() throws IOException {
        sys = new Properties();
        env = new HashMap<>();
        write("config/framework.properties", """
                platform=android
                android.device=android-emulator
                ios.device=ios-simulator
                appium.url=http://framework:4723
                timeout.explicit=15
                capability.newCommandTimeout=300
                """);
        write("config/devices/android-emulator.properties", """
                platform=android
                capability.platformName=Android
                capability.automationName=UiAutomator2
                capability.udid=
                """);
        write("config/devices/ios-simulator.properties", """
                platform=ios
                capability.platformName=iOS
                capability.automationName=XCUITest
                """);
    }

    @Test
    void defaultsSelectAndroidEmulator() {
        FrameworkConfig config = load();

        assertThat(config.platform()).isEqualTo(Platform.ANDROID);
        assertThat(config.device()).isEqualTo("android-emulator");
        assertThat(config.project()).isEmpty();
        assertThat(config.require("appium.url")).isEqualTo("http://framework:4723");
        assertThat(config.getInt("timeout.explicit", 0)).isEqualTo(15);
        assertThat(config.getInt("missing.number", 7)).isEqualTo(7);
    }

    @Test
    void eachLayerOverridesThePreviousOne() throws IOException {
        assertThat(load().require("appium.url")).isEqualTo("http://framework:4723");

        append("config/devices/android-emulator.properties", "appium.url=http://device:4723");
        assertThat(load().require("appium.url")).isEqualTo("http://device:4723");

        write("projects/demo/project.properties", "appium.url=http://project:4723");
        sys.setProperty("project", "demo");
        assertThat(load().require("appium.url")).isEqualTo("http://project:4723");

        write("config/local.properties", "appium.url=http://local:4723");
        assertThat(load().require("appium.url")).isEqualTo("http://local:4723");

        env.put("APPIUM_URL", "http://env:4723");
        assertThat(load().require("appium.url")).isEqualTo("http://env:4723");

        sys.setProperty("appium.url", "http://sysprop:4723");
        FrameworkConfig config = load();
        assertThat(config.require("appium.url")).isEqualTo("http://sysprop:4723");
        assertThat(config.sourceOf("appium.url")).isEqualTo("-Dappium.url");
    }

    @Test
    void blankValueDoesNotOverrideLowerLayer() throws IOException {
        write("config/local.properties", "appium.url=");
        assertThat(load().require("appium.url")).isEqualTo("http://framework:4723");
    }

    @Test
    void platformPropertySelectsThatPlatformsDefaultDevice() {
        sys.setProperty("platform", "ios");
        FrameworkConfig config = load();

        assertThat(config.platform()).isEqualTo(Platform.IOS);
        assertThat(config.device()).isEqualTo("ios-simulator");
        assertThat(config.capabilities()).containsEntry("platformName", "iOS");
    }

    @Test
    void deviceProfileAloneDecidesThePlatform() {
        sys.setProperty("device", "ios-simulator");
        assertThat(load().platform()).isEqualTo(Platform.IOS);
    }

    @Test
    void conflictingPlatformAndDeviceFails() {
        sys.setProperty("platform", "android");
        sys.setProperty("device", "ios-simulator");

        assertThatThrownBy(this::load)
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("Conflicting")
                .hasMessageContaining("ios-simulator");
    }

    @Test
    void unknownDeviceListsAvailableProfiles() {
        sys.setProperty("device", "pixel-9");

        assertThatThrownBy(this::load)
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("pixel-9")
                .hasMessageContaining("android-emulator, ios-simulator");
    }

    @Test
    void unsafeDeviceNameIsRejected() {
        sys.setProperty("device", "../../etc/passwd");
        assertThatThrownBy(this::load).isInstanceOf(ConfigException.class).hasMessageContaining("Invalid device");
    }

    @Test
    void projectIsInferredFromWorkingDirectory() throws IOException {
        write("projects/demo/project.properties", "android.capability.app=apps/demo.apk");
        Path moduleDir = root.resolve("projects/demo");

        FrameworkConfig config = FrameworkConfig.load(sys, env, moduleDir);

        assertThat(config.project()).contains("demo");
        assertThat(config.capabilities()).containsEntry("app", "apps/demo.apk");
    }

    @Test
    void unknownProjectFails() throws IOException {
        Files.createDirectories(root.resolve("projects/demo"));
        sys.setProperty("project", "nope");

        assertThatThrownBy(this::load)
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("nope")
                .hasMessageContaining("demo");
    }

    @Test
    void projectCanChooseItsDefaultPlatform() throws IOException {
        write("projects/ios-only/project.properties", "platform=ios");
        sys.setProperty("project", "ios-only");

        assertThat(load().device()).isEqualTo("ios-simulator");
    }

    @Test
    void capabilitiesMergeGenericAndPlatformSpecificKeys() throws IOException {
        write("config/local.properties", """
                capability.app=generic.apk
                android.capability.app=android.apk
                ios.capability.app=ios.app
                """);
        sys.setProperty("capability.udid", "emulator-5556");

        Map<String, String> caps = load().capabilities();

        assertThat(caps)
                .containsEntry("platformName", "Android")
                .containsEntry("automationName", "UiAutomator2")
                .containsEntry("newCommandTimeout", "300")
                .containsEntry("app", "android.apk")
                .containsEntry("udid", "emulator-5556");
    }

    @Test
    void blankCapabilitiesAreSkipped() {
        assertThat(load().capabilities()).doesNotContainKey("udid");
    }

    @Test
    void valuesCanReferenceOtherKeys() throws IOException {
        write("config/local.properties", """
                appium.host=10.0.0.5
                appium.url=http://${appium.host}:4723
                """);
        assertThat(load().require("appium.url")).isEqualTo("http://10.0.0.5:4723");
    }

    @Test
    void circularReferenceFails() throws IOException {
        write("config/local.properties", """
                a=${b}
                b=${a}
                """);
        assertThatThrownBy(() -> load().find("a"))
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("Circular");
    }

    @Test
    void referenceToMissingKeyFails() throws IOException {
        write("config/local.properties", "a=${nope}");
        assertThatThrownBy(() -> load().find("a"))
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("${nope}");
    }

    @Test
    void requireReportsHowToSetMissingKey() {
        assertThatThrownBy(() -> load().require("report.dir"))
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("REPORT_DIR")
                .hasMessageContaining("-Dreport.dir");
    }

    @Test
    void invalidBooleanAndNumberFailWithSource() throws IOException {
        write("config/local.properties", """
                flag=yes
                timeout.explicit=fast
                """);
        FrameworkConfig config = load();

        assertThatThrownBy(() -> config.getBoolean("flag", false)).hasMessageContaining("config/local.properties");
        assertThatThrownBy(() -> config.getInt("timeout.explicit", 0)).hasMessageContaining("whole number");
        assertThat(config.getBoolean("missing.flag", true)).isTrue();
    }

    @Test
    void pathsResolveAgainstRoot() throws IOException {
        write("config/local.properties", "screenshot.dir=target/screenshots");
        assertThat(load().requirePath("screenshot.dir"))
                .isEqualTo(root.toRealPath().resolve("target/screenshots"));
    }

    @Test
    void describeMasksSecrets() throws IOException {
        write("config/local.properties", "cloud.accessKey=super-secret");
        String text = load().describe();

        assertThat(text).contains("cloud.accessKey").contains("******").doesNotContain("super-secret");
    }

    // ------------------------------------------------------------------ helpers

    @Test
    void platformWebSelectsTheWebDeviceProfile() throws IOException {
        append("config/framework.properties", "web.device=chrome");
        write("config/devices/chrome.properties", """
                platform=web
                web.browser=chrome
                web.capability.acceptInsecureCerts=true
                """);
        sys.setProperty("platform", "web");

        FrameworkConfig config = load();

        assertThat(config.platform()).isEqualTo(Platform.WEB);
        assertThat(config.device()).isEqualTo("chrome");
        assertThat(config.require("web.browser")).isEqualTo("chrome");
    }

    @Test
    void webDeviceProfileSetsThePlatform() throws IOException {
        write("config/devices/chrome.properties", "platform=web");
        sys.setProperty("device", "chrome");

        assertThat(load().platform()).isEqualTo(Platform.WEB);
    }

    @Test
    void webUsesOnlyWebCapabilities() throws IOException {
        append("config/framework.properties", "web.device=chrome");
        write("config/devices/chrome.properties", """
                platform=web
                web.capability.pageLoadStrategy=eager
                """);
        sys.setProperty("platform", "web");
        sys.setProperty("capability.udid", "ignored-on-web");

        assertThat(load().capabilities()).containsOnly(Map.entry("pageLoadStrategy", "eager"));
    }

    @Test
    void webWithoutDeviceProfileExplainsWhatToSet() {
        sys.setProperty("platform", "web");

        assertThatThrownBy(this::load)
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("web.device");
    }

    private FrameworkConfig load() {
        return FrameworkConfig.load(sys, env, root);
    }

    private void write(String relative, String content) throws IOException {
        Path file = root.resolve(relative);
        Files.createDirectories(file.getParent());
        Files.writeString(file, content);
    }

    private void append(String relative, String line) throws IOException {
        Path file = root.resolve(relative);
        Files.writeString(file, Files.readString(file) + System.lineSeparator() + line);
    }
}
