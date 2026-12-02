package com.automation.core.driver;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import com.automation.core.config.ConfigException;
import com.automation.core.config.FrameworkConfig;
import com.automation.core.config.Platform;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import java.util.Properties;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.openqa.selenium.Dimension;

class WebOptionsBuilderTest {

    @TempDir
    Path root;

    private final Properties sys = new Properties();

    @BeforeEach
    void setUp() throws IOException {
        write("config/framework.properties", """
                platform=web
                android.device=emu
                web.device=chrome
                capability.newCommandTimeout=300
                capability.noReset=true
                """);
        write("config/devices/emu.properties", """
                platform=android
                capability.automationName=UiAutomator2
                """);
        write("config/devices/chrome.properties", """
                platform=web
                web.browser=chrome
                web.headless=false
                web.arguments=--lang=en-US  --window-position=0,0
                web.capability.acceptInsecureCerts=true
                web.capability.pageLoadStrategy=eager
                """);
    }

    @Test
    void chromeGetsArgumentsAndOnlyWebCapabilities() {
        sys.setProperty("web.headless", "true");
        FrameworkConfig config = load();
        Map<String, Object> caps = WebOptionsBuilder.build(config).asMap();

        assertThat(config.platform()).isEqualTo(Platform.WEB);
        assertThat(caps).containsEntry("browserName", "chrome")
                .containsEntry("acceptInsecureCerts", true)
                .containsEntry("pageLoadStrategy", "eager")
                .doesNotContainKeys("appium:noReset", "noReset", "newCommandTimeout", "appium:newCommandTimeout");
        assertThat(chromeArgs(caps)).containsExactly("--headless=new", "--lang=en-US", "--window-position=0,0");
    }

    @Test
    void firefoxUsesItsOwnHeadlessFlag() {
        sys.setProperty("web.browser", "Firefox");
        sys.setProperty("web.headless", "true");
        Map<String, Object> caps = WebOptionsBuilder.build(load()).asMap();

        assertThat(caps).containsEntry("browserName", "firefox");
        @SuppressWarnings("unchecked")
        Map<String, Object> ff = (Map<String, Object>) caps.get("moz:firefoxOptions");
        assertThat(ff.get("args")).isEqualTo(List.of("-headless", "--lang=en-US", "--window-position=0,0"));
    }

    @Test
    void unknownBrowserFailsWithSupportedList() {
        sys.setProperty("web.browser", "safari");

        assertThatThrownBy(() -> WebOptionsBuilder.build(load()))
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("safari")
                .hasMessageContaining("chrome, firefox, edge");
    }

    @Test
    void appiumCapabilityBuilderRefusesWeb() {
        assertThatThrownBy(() -> CapabilityBuilder.build(load())).hasMessageContaining("WebOptionsBuilder");
    }

    @Test
    void windowSizeIsParsed() {
        assertThat(DriverFactory.windowSize("1366x900")).isEqualTo(new Dimension(1366, 900));
        assertThat(DriverFactory.windowSize(" 800 X 600 ")).isEqualTo(new Dimension(800, 600));
        assertThatThrownBy(() -> DriverFactory.windowSize("big")).hasMessageContaining("1366x900");
    }

    @SuppressWarnings("unchecked")
    private static List<String> chromeArgs(Map<String, Object> caps) {
        Map<String, Object> chrome = (Map<String, Object>) caps.get("goog:chromeOptions");
        return (List<String>) chrome.get("args");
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
