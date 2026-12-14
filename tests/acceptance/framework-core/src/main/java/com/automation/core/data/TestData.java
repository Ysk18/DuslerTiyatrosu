package com.automation.core.data;

import com.automation.core.config.ConfigException;
import com.automation.core.config.ConfigManager;
import com.automation.core.config.FrameworkConfig;
import java.io.IOException;
import java.io.Reader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Optional;
import java.util.Properties;
import java.util.concurrent.ConcurrentHashMap;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Resolves {@code ${key}} placeholders in step arguments, e.g.
 * {@code I send "${valid.password}" to "PASSWORD_FIELD"}.
 *
 * <p>Lookup order: {@code -Dkey} → environment variable ({@code VALID_PASSWORD}) → the project's
 * test data file ({@code testdata.file}, default {@code projects/<project>/testdata.properties})
 * → any configuration file (e.g. {@code config/local.properties} for per-machine secrets).
 * Blank values count as not set. Text without placeholders is returned unchanged.
 */
public final class TestData {

    private static final Pattern PLACEHOLDER = Pattern.compile("\\$\\{([^}]+)}");
    private static final Map<Path, Map<String, String>> FILES = new ConcurrentHashMap<>();

    private TestData() {}

    public static String resolve(String text) {
        return resolve(text, ConfigManager.get(), System.getenv());
    }

    static String resolve(String text, FrameworkConfig config, Map<String, String> env) {
        if (text == null || !text.contains("${")) {
            return text;
        }
        Matcher m = PLACEHOLDER.matcher(text);
        StringBuilder out = new StringBuilder();
        while (m.find()) {
            String key = m.group(1).trim();
            String value = lookup(key, config, env).orElseThrow(() -> new ConfigException("Test data '${" + key
                    + "}' is not defined. Add '" + key + "=...' to " + describeFile(config)
                    + ", or set env " + FrameworkConfig.envName(key) + " / -D" + key + "=..."));
            m.appendReplacement(out, Matcher.quoteReplacement(value));
        }
        m.appendTail(out);
        return out.toString();
    }

    private static Optional<String> lookup(String key, FrameworkConfig config, Map<String, String> env) {
        String sys = System.getProperty(key);
        if (notBlank(sys)) {
            return Optional.of(sys.trim());
        }
        String fromEnv = env.get(FrameworkConfig.envName(key));
        if (notBlank(fromEnv)) {
            return Optional.of(fromEnv.trim());
        }
        Optional<Path> file = file(config);
        if (file.isPresent()) {
            String v = load(file.get()).get(key);
            if (notBlank(v)) {
                return Optional.of(v);
            }
        }
        return config.find(key);
    }

    static Optional<Path> file(FrameworkConfig config) {
        Optional<Path> explicit = config.findPath("testdata.file");
        if (explicit.isPresent()) {
            return explicit;
        }
        return config.project().map(p -> config.paths().resolve(FrameworkConfig.PROJECTS_DIR + "/" + p + "/testdata.properties"));
    }

    private static Map<String, String> load(Path file) {
        return FILES.computeIfAbsent(file, f -> {
            if (!Files.isRegularFile(f)) {
                return Map.of();
            }
            Properties p = new Properties();
            try (Reader r = Files.newBufferedReader(f, StandardCharsets.UTF_8)) {
                p.load(r);
            } catch (IOException e) {
                throw new ConfigException("Cannot read test data file " + f + ": " + e.getMessage(), e);
            }
            Map<String, String> values = new ConcurrentHashMap<>();
            p.stringPropertyNames().forEach(k -> values.put(k.trim(), p.getProperty(k).trim()));
            return values;
        });
    }

    private static String describeFile(FrameworkConfig config) {
        return file(config).map(Path::toString).orElse("a test data file (set testdata.file)");
    }

    private static boolean notBlank(String s) {
        return s != null && !s.isBlank();
    }
}
