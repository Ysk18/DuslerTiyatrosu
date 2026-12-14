package com.automation.core.config;

import java.io.IOException;
import java.io.Reader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Optional;
import java.util.Properties;
import java.util.Set;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Collectors;
import java.util.stream.Stream;

/**
 * Immutable, layered configuration. Later layers override earlier ones:
 *
 * <ol>
 *   <li>{@code config/framework.properties}</li>
 *   <li>{@code config/devices/<device>.properties}</li>
 *   <li>{@code projects/<project>/project.properties}</li>
 *   <li>{@code config/local.properties} (per machine, git-ignored)</li>
 *   <li>environment variables ({@code appium.url} → {@code APPIUM_URL})</li>
 *   <li>system properties ({@code -Dappium.url=...})</li>
 * </ol>
 *
 * <p>Blank values count as "not set", so they never override a lower layer. Values may reference
 * other keys with {@code ${key}}.
 *
 * <p>Use {@link ConfigManager#get()} for the shared instance; {@link #load(Properties, Map, Path)}
 * exists so tests can supply their own inputs.
 */
public final class FrameworkConfig {

    public static final String FRAMEWORK_FILE = "config/framework.properties";
    public static final String LOCAL_FILE = "config/local.properties";
    public static final String DEVICES_DIR = "config/devices";
    public static final String PROJECTS_DIR = "projects";
    public static final String PROJECT_FILE = "project.properties";
    public static final String CAPABILITY_PREFIX = "capability.";

    private static final Pattern PLACEHOLDER = Pattern.compile("\\$\\{([^}]+)}");
    private static final Pattern SAFE_NAME = Pattern.compile("[A-Za-z0-9._-]+");
    private static final Pattern SECRET_KEY =
            Pattern.compile("(?i).*(password|secret|token|apikey|accesskey).*");

    private record Layer(String name, Map<String, String> values) {
        static Layer empty(String name) {
            return new Layer(name, Map.of());
        }
    }

    private record Value(String value, String source) {}

    private final Properties sys;
    private final Map<String, String> env;
    private final PathResolver paths;
    private final String project;
    private final String device;
    private final List<Layer> fileLayers;
    private final Platform platform;

    /** Loads configuration from the real JVM system properties, environment and working directory. */
    public static FrameworkConfig load() {
        return load(System.getProperties(), System.getenv(), Path.of(System.getProperty("user.dir")));
    }

    public static FrameworkConfig load(Properties sys, Map<String, String> env, Path workingDir) {
        return new FrameworkConfig(sys, env, workingDir);
    }

    private FrameworkConfig(Properties sys, Map<String, String> env, Path workingDir) {
        this.sys = new Properties();
        this.sys.putAll(sys);
        this.env = Map.copyOf(env);
        this.paths = new PathResolver(PathResolver.detectRoot(this.sys, this.env, workingDir));

        Layer framework = readLayer(FRAMEWORK_FILE, true);
        Layer local = readLayer(LOCAL_FILE, false);

        // Step 1: which project? Explicit "project" key, otherwise inferred from the working dir.
        List<Layer> preliminary = List.of(framework, local);
        this.project = lookup("project", preliminary).map(Value::value)
                .or(() -> PathResolver.inferProject(paths.root(), workingDir))
                .orElse(null);
        Layer projectLayer = project == null ? Layer.empty("project") : loadProject(project);

        // Step 2: which device profile? Explicit "device", otherwise "<platform>.device".
        List<Layer> selection = List.of(framework, projectLayer, local);
        Platform requested = Platform.from(lookup("platform", selection).map(Value::value)
                .orElseThrow(() -> new ConfigException("'platform' is not set (" + Platform.supported() + ")")));
        this.device = lookup("device", selection).map(Value::value)
                .or(() -> lookup(requested.key() + ".device", selection).map(Value::value))
                .orElseThrow(() -> new ConfigException("No device profile selected. Set 'device' or '"
                        + requested.key() + ".device' (a file name in " + DEVICES_DIR + ")."));
        Layer deviceLayer = loadDevice(device);

        // Step 3: final stack. The device profile can change the platform (e.g. -Ddevice=ios-real).
        this.fileLayers = List.of(framework, deviceLayer, projectLayer, local);
        this.platform = Platform.from(require("platform"));

        String devicePlatform = deviceLayer.values().get("platform");
        if (devicePlatform != null && !devicePlatform.isBlank() && Platform.from(devicePlatform) != platform) {
            throw new ConfigException("Conflicting configuration: platform is '" + platform.key()
                    + "' (from " + sourceOf("platform") + ") but device profile '" + device
                    + "' is for '" + devicePlatform + "'. Change one of them, e.g. -Dplatform="
                    + devicePlatform + " or pick a device profile for " + platform.key() + ".");
        }
    }

    // ------------------------------------------------------------------ selection results

    public Platform platform() {
        return platform;
    }

    /** Name of the active device profile (file name in {@code config/devices/}). */
    public String device() {
        return device;
    }

    /** Active project (folder name under {@code projects/}), if any. */
    public Optional<String> project() {
        return Optional.ofNullable(project);
    }

    public Path root() {
        return paths.root();
    }

    public PathResolver paths() {
        return paths;
    }

    // ------------------------------------------------------------------ value access

    /** The value of {@code key} with {@code ${...}} references resolved, or empty if not set. */
    public Optional<String> find(String key) {
        return resolve(key, new ArrayList<>());
    }

    public String get(String key, String defaultValue) {
        return find(key).orElse(defaultValue);
    }

    /** Like {@link #find(String)} but fails with a clear message if the key is not set. */
    public String require(String key) {
        return find(key).orElseThrow(() -> new ConfigException("Required configuration '" + key
                + "' is not set. Add it to a config file, set env " + envName(key) + ", or pass -D" + key + "=..."));
    }

    public int getInt(String key, int defaultValue) {
        Optional<String> v = find(key);
        if (v.isEmpty()) {
            return defaultValue;
        }
        try {
            return Integer.parseInt(v.get());
        } catch (NumberFormatException e) {
            throw new ConfigException("'" + key + "' must be a whole number but is '" + v.get()
                    + "' (from " + sourceOf(key) + ")");
        }
    }

    public boolean getBoolean(String key, boolean defaultValue) {
        Optional<String> v = find(key);
        if (v.isEmpty()) {
            return defaultValue;
        }
        return switch (v.get().toLowerCase(Locale.ROOT)) {
            case "true" -> true;
            case "false" -> false;
            default -> throw new ConfigException("'" + key + "' must be true or false but is '" + v.get()
                    + "' (from " + sourceOf(key) + ")");
        };
    }

    /** A configured path, resolved against the repository root (see {@link PathResolver#resolve}). */
    public Optional<Path> findPath(String key) {
        return find(key).map(paths::resolve);
    }

    public Path requirePath(String key) {
        return paths.resolve(require(key));
    }

    /** Where the effective value of {@code key} comes from, e.g. "config/local.properties". */
    public String sourceOf(String key) {
        return lookup(key, fileLayers).map(Value::source).orElse("not set");
    }

    /**
     * Driver capabilities. Mobile: every {@code capability.<name>} key, then every
     * {@code <platform>.capability.<name>} key on top (platform-specific wins); names come without
     * the {@code appium:} vendor prefix. Web: only {@code web.capability.<name>} keys, because the
     * generic {@code capability.*} keys are Appium settings that browsers reject. Blank values are skipped.
     */
    public Map<String, String> capabilities() {
        Map<String, String> caps = new TreeMap<>();
        if (platform.isMobile()) {
            collectPrefixed(CAPABILITY_PREFIX, caps);
        }
        collectPrefixed(platform.key() + "." + CAPABILITY_PREFIX, caps);
        return Collections.unmodifiableMap(caps);
    }

    /** Human-readable dump of every effective value and its source. Secrets are masked. */
    public String describe() {
        Set<String> keys = new TreeSet<>();
        fileLayers.forEach(l -> keys.addAll(l.values().keySet()));
        StringBuilder sb = new StringBuilder()
                .append("Configuration: root=").append(paths.root())
                .append(", project=").append(project == null ? "-" : project)
                .append(", platform=").append(platform.key())
                .append(", device=").append(device).append(System.lineSeparator());
        for (String key : keys) {
            Optional<Value> raw = lookup(key, fileLayers);
            if (raw.isEmpty()) {
                continue;
            }
            String shown = SECRET_KEY.matcher(key).matches() ? "******" : find(key).orElse("");
            sb.append(String.format("  %-38s = %-38s [%s]%n", key, shown, raw.get().source()));
        }
        return sb.toString();
    }

    // ------------------------------------------------------------------ internals

    private void collectPrefixed(String prefix, Map<String, String> into) {
        Set<String> keys = new TreeSet<>();
        fileLayers.forEach(l -> l.values().keySet().stream().filter(k -> k.startsWith(prefix)).forEach(keys::add));
        sys.stringPropertyNames().stream().filter(k -> k.startsWith(prefix)).forEach(keys::add);
        for (String key : keys) {
            String name = key.substring(prefix.length());
            if (!name.isEmpty()) {
                find(key).ifPresent(v -> into.put(name, v));
            }
        }
    }

    /** Raw lookup through the layers, highest priority first. Blank values are skipped. */
    private Optional<Value> lookup(String key, List<Layer> layers) {
        String s = sys.getProperty(key);
        if (s != null && !s.isBlank()) {
            return Optional.of(new Value(s.trim(), "-D" + key));
        }
        String envKey = envName(key);
        String e = env.get(envKey);
        if (e != null && !e.isBlank()) {
            return Optional.of(new Value(e.trim(), "env " + envKey));
        }
        for (int i = layers.size() - 1; i >= 0; i--) {
            String v = layers.get(i).values().get(key);
            if (v != null && !v.isBlank()) {
                return Optional.of(new Value(v, layers.get(i).name()));
            }
        }
        if (PathResolver.ROOT_PROPERTY.equals(key)) {
            return Optional.of(new Value(paths.root().toString(), "detected"));
        }
        return Optional.empty();
    }

    private Optional<String> resolve(String key, List<String> chain) {
        Optional<Value> raw = lookup(key, fileLayers);
        if (raw.isEmpty()) {
            return Optional.empty();
        }
        if (chain.contains(key)) {
            throw new ConfigException("Circular reference in configuration: "
                    + String.join(" -> ", chain) + " -> " + key);
        }
        chain.add(key);
        try {
            Matcher m = PLACEHOLDER.matcher(raw.get().value());
            StringBuilder out = new StringBuilder();
            while (m.find()) {
                String ref = m.group(1).trim();
                String resolved = resolve(ref, chain).orElseThrow(() -> new ConfigException(
                        "'" + key + "' (from " + raw.get().source() + ") refers to ${" + ref + "}, which is not set"));
                m.appendReplacement(out, Matcher.quoteReplacement(resolved));
            }
            m.appendTail(out);
            return Optional.of(out.toString());
        } finally {
            chain.remove(chain.size() - 1);
        }
    }

    private Layer loadProject(String name) {
        requireSafeName("project", name);
        Path dir = paths.resolve(PROJECTS_DIR + "/" + name);
        if (!Files.isDirectory(dir)) {
            throw new ConfigException("Project '" + name + "' does not exist (expected folder " + dir
                    + "). Available projects: " + listNames(paths.resolve(PROJECTS_DIR), true));
        }
        return readLayer(PROJECTS_DIR + "/" + name + "/" + PROJECT_FILE, false);
    }

    private Layer loadDevice(String name) {
        requireSafeName("device", name);
        String relative = DEVICES_DIR + "/" + name + ".properties";
        if (!Files.isRegularFile(paths.resolve(relative))) {
            throw new ConfigException("Device profile '" + name + "' not found (expected " + relative
                    + "). Available profiles: " + listNames(paths.resolve(DEVICES_DIR), false));
        }
        return readLayer(relative, true);
    }

    private Layer readLayer(String relative, boolean required) {
        Path file = paths.resolve(relative);
        if (!Files.isRegularFile(file)) {
            if (required) {
                throw new ConfigException("Missing configuration file " + file);
            }
            return Layer.empty(relative);
        }
        Properties p = new Properties();
        try (Reader reader = Files.newBufferedReader(file, StandardCharsets.UTF_8)) {
            p.load(reader);
        } catch (IOException | IllegalArgumentException ex) {
            throw new ConfigException("Cannot read configuration file " + file + ": " + ex.getMessage(), ex);
        }
        Map<String, String> values = new LinkedHashMap<>();
        for (String k : p.stringPropertyNames()) {
            values.put(k.trim(), p.getProperty(k).trim());
        }
        return new Layer(relative, Map.copyOf(values));
    }

    private static void requireSafeName(String what, String name) {
        if (!SAFE_NAME.matcher(name).matches()) {
            throw new ConfigException("Invalid " + what + " name '" + name
                    + "': use only letters, digits, '.', '_' and '-'");
        }
    }

    private static String listNames(Path dir, boolean directories) {
        if (!Files.isDirectory(dir)) {
            return "(none)";
        }
        try (Stream<Path> s = Files.list(dir)) {
            String names = s.filter(p -> directories ? Files.isDirectory(p) : p.toString().endsWith(".properties"))
                    .map(p -> p.getFileName().toString().replaceFirst("\\.properties$", ""))
                    .filter(n -> !n.startsWith("."))
                    .sorted()
                    .collect(Collectors.joining(", "));
            return names.isEmpty() ? "(none)" : names;
        } catch (IOException e) {
            return "(unreadable)";
        }
    }

    /** {@code appium.url} → {@code APPIUM_URL}, {@code capability.udid} → {@code CAPABILITY_UDID}. */
    public static String envName(String key) {
        return key.replaceAll("[^A-Za-z0-9]", "_").toUpperCase(Locale.ROOT);
    }
}
