package com.automation.core.config;

import static org.assertj.core.api.Assertions.assertThat;

import com.automation.core.driver.CapabilityBuilder;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Properties;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;

/**
 * The shipped defaults in {@code config/} (not a fixture). They are copied into a temporary root so
 * a machine's {@code config/local.properties} does not change the answer.
 */
class ShippedConfigTest {

    @TempDir
    Path root;

    /**
     * Debug builds keep one version (pubspec {@code 0.1.0+1}), and Appium skips installing an app
     * whose version is already on the device: without this the run tests whatever build was
     * installed last, not the one in {@code capability.app}.
     */
    @ParameterizedTest
    @ValueSource(strings = {"android-emulator", "android-real", "ios-simulator", "ios-real"})
    void everyMobileRunInstallsTheAppUnderTest(String device) throws IOException {
        Path shipped = Path.of(System.getProperty("user.dir")).resolve("..").resolve("config").normalize();
        copy(shipped.resolve("framework.properties"), "config/framework.properties");
        copy(shipped.resolve("devices").resolve(device + ".properties"), "config/devices/" + device + ".properties");
        Properties sys = new Properties();
        sys.setProperty("device", device);

        Map<String, Object> caps = CapabilityBuilder.build(FrameworkConfig.load(sys, Map.of(), root)).asMap();

        assertThat(caps).containsEntry("appium:enforceAppInstall", true);
    }

    private void copy(Path from, String to) throws IOException {
        Path target = root.resolve(to);
        Files.createDirectories(target.getParent());
        Files.copy(from, target);
    }
}
