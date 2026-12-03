package com.automation.core.data;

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

class TestDataTest {

    @TempDir
    Path root;

    private FrameworkConfig config;

    @BeforeEach
    void setUp() throws IOException {
        write("config/framework.properties", "platform=android\nandroid.device=emu\n");
        write("config/devices/emu.properties", "platform=android\n");
        write("config/local.properties", "valid.password=from-local\n");
        write("projects/demo/testdata.properties", """
                valid.username=demo-user
                valid.password=
                """);
        Properties sys = new Properties();
        sys.setProperty("project", "demo");
        config = FrameworkConfig.load(sys, Map.of(), root);
    }

    @Test
    void plainTextIsUnchanged() {
        assertThat(TestData.resolve("hello", config, Map.of())).isEqualTo("hello");
    }

    @Test
    void placeholderComesFromProjectTestDataFile() {
        assertThat(TestData.resolve("${valid.username}", config, Map.of())).isEqualTo("demo-user");
    }

    @Test
    void blankTestDataFallsBackToLocalConfig() {
        assertThat(TestData.resolve("${valid.password}", config, Map.of())).isEqualTo("from-local");
    }

    @Test
    void environmentVariableWins() {
        assertThat(TestData.resolve("${valid.username}", config, Map.of("VALID_USERNAME", "ci-user")))
                .isEqualTo("ci-user");
    }

    @Test
    void placeholdersCanBeMixedWithText() {
        assertThat(TestData.resolve("user=${valid.username}!", config, Map.of())).isEqualTo("user=demo-user!");
    }

    @Test
    void unknownPlaceholderExplainsWhereToDefineIt() {
        assertThatThrownBy(() -> TestData.resolve("${otp.code}", config, Map.of()))
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("testdata.properties")
                .hasMessageContaining("OTP_CODE");
    }

    private void write(String relative, String content) throws IOException {
        Path file = root.resolve(relative);
        Files.createDirectories(file.getParent());
        Files.writeString(file, content);
    }
}
