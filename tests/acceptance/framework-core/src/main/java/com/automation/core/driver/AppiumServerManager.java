package com.automation.core.driver;

import com.automation.core.config.ConfigException;
import com.automation.core.config.FrameworkConfig;
import io.appium.java_client.service.local.AppiumDriverLocalService;
import io.appium.java_client.service.local.AppiumServiceBuilder;
import io.appium.java_client.service.local.flags.GeneralServerFlag;
import java.io.IOException;
import java.net.URI;
import java.net.URL;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * Provides the Appium server URL. With {@code appium.autoStart=true} it starts a local server
 * (once per JVM, stopped on exit) unless one is already answering at {@code appium.url}.
 */
public final class AppiumServerManager {

    private static final Logger log = LoggerFactory.getLogger(AppiumServerManager.class);
    private static final HttpClient HTTP =
            HttpClient.newBuilder().connectTimeout(Duration.ofSeconds(3)).build();
    private static AppiumDriverLocalService service;
    private static java.io.OutputStream logStream;

    private AppiumServerManager() {}

    public static synchronized URL serverUrl(FrameworkConfig config) {
        URL configured = parseUrl(config.require("appium.url"));
        if (!config.getBoolean("appium.autoStart", false)) {
            if (!isReachable(configured)) {
                throw new ConfigException("Appium server is not reachable at " + configured
                        + ". Start it in a terminal with 'appium', set appium.autoStart=true, "
                        + "or point appium.url at a running server.");
            }
            return configured;
        }
        if (service != null && service.isRunning()) {
            return service.getUrl();
        }
        if (isReachable(configured)) {
            log.info("Appium already running at {}, reusing it", configured);
            return configured;
        }
        return start(config, configured);
    }

    private static URL start(FrameworkConfig config, URL configured) {
        int port = configured.getPort() > 0 ? configured.getPort() : AppiumServiceBuilder.DEFAULT_APPIUM_PORT;
        AppiumServiceBuilder builder = new AppiumServiceBuilder()
                .withIPAddress(configured.getHost())
                .usingPort(port)
                .withTimeout(Duration.ofSeconds(60))
                .withArgument(GeneralServerFlag.SESSION_OVERRIDE);
        config.findPath("appium.nodePath").ifPresent(p -> builder.usingDriverExecutable(p.toFile()));
        config.findPath("appium.mainJs").ifPresent(p -> builder.withAppiumJS(p.toFile()));

        service = AppiumDriverLocalService.buildService(builder);
        service.clearOutPutStreams();
        config.findPath("appium.logFile").ifPresent(AppiumServerManager::logTo);

        log.info("Starting Appium server on {}:{}", configured.getHost(), port);
        try {
            service.start();
        } catch (RuntimeException e) {
            throw new ConfigException("Could not start Appium automatically: " + e.getMessage()
                    + ". Check that 'appium' works in a terminal, or set appium.nodePath / appium.mainJs.", e);
        }
        Runtime.getRuntime().addShutdownHook(new Thread(AppiumServerManager::stop, "appium-server-stop"));
        return service.getUrl();
    }

    public static synchronized void stop() {
        if (service != null && service.isRunning()) {
            log.info("Stopping Appium server");
            service.stop();
        }
        if (logStream != null) {
            try {
                logStream.close();
            } catch (IOException ignored) {
                // best effort while shutting down
            }
            logStream = null;
        }
    }

    private static void logTo(Path file) {
        try {
            Files.createDirectories(file.getParent());
            logStream = Files.newOutputStream(file);
            service.addOutPutStream(logStream);
            log.info("Appium server log: {}", file);
        } catch (IOException e) {
            log.warn("Cannot write Appium log to {}: {}", file, e.getMessage());
        }
    }

    static boolean isReachable(URL base) {
        String url = base.toString().replaceAll("/+$", "") + "/status";
        try {
            HttpResponse<Void> response = HTTP.send(
                    HttpRequest.newBuilder(URI.create(url)).timeout(Duration.ofSeconds(5)).GET().build(),
                    HttpResponse.BodyHandlers.discarding());
            return response.statusCode() == 200;
        } catch (IOException e) {
            return false;
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return false;
        }
    }

    private static URL parseUrl(String value) {
        try {
            return URI.create(value).toURL();
        } catch (Exception e) {
            throw new ConfigException("appium.url is not a valid URL: '" + value + "'");
        }
    }
}
