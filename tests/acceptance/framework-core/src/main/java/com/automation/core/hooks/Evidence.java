package com.automation.core.hooks;

import com.automation.core.config.FrameworkConfig;
import com.automation.core.driver.DriverManager;
import io.cucumber.java.Scenario;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import org.openqa.selenium.OutputType;
import org.openqa.selenium.TakesScreenshot;
import org.openqa.selenium.WebDriver;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * Saves a screenshot and the page source of a failed scenario (screen XML on mobile, HTML on web)
 * and attaches them to the report.
 */
final class Evidence {

    private static final Logger log = LoggerFactory.getLogger(Evidence.class);
    private static final DateTimeFormatter STAMP = DateTimeFormatter.ofPattern("yyyyMMdd-HHmmss");

    private Evidence() {}

    static void captureFailure(Scenario scenario, FrameworkConfig config) {
        Path dir = config.findPath("evidence.dir").orElse(config.paths().resolve("target/failure-evidence"));
        String base = LocalDateTime.now().format(STAMP) + "_" + safe(scenario.getName());

        if (config.getBoolean("screenshot.onFailure", true)) {
            try {
                byte[] png = ((TakesScreenshot) DriverManager.get()).getScreenshotAs(OutputType.BYTES);
                scenario.attach(png, "image/png", "screenshot");
                write(dir.resolve(base + ".png"), png);
            } catch (RuntimeException e) {
                log.warn("Could not take screenshot: {}", e.getMessage());
            }
        }
        if (config.getBoolean("pageSource.onFailure", true)) {
            // Mobile: the screen's element tree as XML. Web: the page's current HTML (DOM).
            boolean web = !config.platform().isMobile();
            try {
                WebDriver driver = DriverManager.get();
                String source = driver.getPageSource();
                scenario.attach(source, web ? "text/html" : "text/xml", "page-source");
                write(dir.resolve(base + (web ? ".html" : ".xml")), source.getBytes(StandardCharsets.UTF_8));
            } catch (RuntimeException e) {
                log.warn("Could not read page source: {}", e.getMessage());
            }
        }
    }

    private static void write(Path file, byte[] content) {
        try {
            Files.createDirectories(file.getParent());
            Files.write(file, content);
            log.info("Saved {}", file);
        } catch (IOException e) {
            log.warn("Could not write {}: {}", file, e.getMessage());
        }
    }

    private static String safe(String name) {
        String s = name.replaceAll("[^A-Za-z0-9._-]+", "_").replaceAll("^_+|_+$", "");
        if (s.isEmpty()) {
            s = "scenario";
        }
        return s.length() > 80 ? s.substring(0, 80) : s;
    }
}
