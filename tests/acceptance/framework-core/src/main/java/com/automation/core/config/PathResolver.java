package com.automation.core.config;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.Properties;

/**
 * Finds the repository root at runtime and resolves relative paths against it, so no absolute
 * path is ever hardcoded and the framework works wherever it is cloned.
 */
public final class PathResolver {

    /** System property with the root (surefire sets it from the root POM). */
    public static final String ROOT_PROPERTY = "framework.root";
    /** Environment variable alternative, e.g. for IDE runs. */
    public static final String ROOT_ENV = "FRAMEWORK_ROOT";
    /** A directory is the root when it contains this file. */
    public static final String MARKER = "config/framework.properties";

    private final Path root;

    public PathResolver(Path root) {
        this.root = root.toAbsolutePath().normalize();
    }

    public Path root() {
        return root;
    }

    /**
     * Resolves a configured path. Relative paths are resolved against the repository root,
     * absolute paths are kept, and a leading {@code ~/} means the user's home directory.
     */
    public Path resolve(String path) {
        if (path == null || path.isBlank()) {
            throw new ConfigException("Cannot resolve an empty path");
        }
        String p = path.trim();
        if (p.equals("~") || p.startsWith("~/")) {
            return Path.of(System.getProperty("user.home") + p.substring(1)).normalize();
        }
        Path candidate = Path.of(p);
        return (candidate.isAbsolute() ? candidate : root.resolve(candidate)).normalize();
    }

    /**
     * Locates the root. Candidates, in order: {@code -Dframework.root}, {@code FRAMEWORK_ROOT},
     * the working directory. From each candidate it walks up the folder tree until it finds
     * {@link #MARKER}, so running from a project sub-module also works.
     */
    public static Path detectRoot(Properties sys, Map<String, String> env, Path workingDir) {
        List<Path> candidates = new ArrayList<>();
        addIfPresent(candidates, sys.getProperty(ROOT_PROPERTY));
        addIfPresent(candidates, env.get(ROOT_ENV));
        if (workingDir != null) {
            candidates.add(workingDir);
        }
        for (Path candidate : candidates) {
            Optional<Path> found = findUpwards(candidate);
            if (found.isPresent()) {
                return found.get();
            }
        }
        throw new ConfigException("Could not find the framework root (a folder containing " + MARKER
                + "). Searched upwards from: " + candidates
                + ". Run Maven from inside the repository, or set -D" + ROOT_PROPERTY + "=<path> or "
                + ROOT_ENV + "=<path>.");
    }

    /**
     * If the working directory is inside {@code projects/<name>/...}, returns {@code <name>}.
     * Maven runs each module's tests with the module folder as working directory.
     */
    public static Optional<String> inferProject(Path root, Path workingDir) {
        if (workingDir == null) {
            return Optional.empty();
        }
        Path projects = normalize(root).resolve(FrameworkConfig.PROJECTS_DIR);
        Path wd = normalize(workingDir);
        if (wd.startsWith(projects) && !wd.equals(projects)) {
            return Optional.of(projects.relativize(wd).getName(0).toString());
        }
        return Optional.empty();
    }

    private static Optional<Path> findUpwards(Path start) {
        for (Path dir = normalize(start); dir != null; dir = dir.getParent()) {
            if (Files.isRegularFile(dir.resolve(MARKER))) {
                return Optional.of(dir);
            }
        }
        return Optional.empty();
    }

    private static Path normalize(Path p) {
        Path abs = p.toAbsolutePath().normalize();
        try {
            return abs.toRealPath();
        } catch (Exception e) {
            return abs;
        }
    }

    private static void addIfPresent(List<Path> list, String value) {
        if (value != null && !value.isBlank()) {
            list.add(Path.of(value.trim()));
        }
    }
}
