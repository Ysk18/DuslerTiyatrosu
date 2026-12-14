package com.automation.core.pages;

import com.automation.core.config.ConfigManager;
import com.automation.core.pages.annotations.Page;
import java.lang.reflect.Modifier;
import java.util.Arrays;
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.concurrent.ConcurrentHashMap;
import java.util.stream.Collectors;

/**
 * All page classes of a project, found by scanning the package(s) in {@code pages.package}
 * (sub-packages included, so pages can be organised in folders).
 *
 * <p>Every top-level, non-abstract class there that declares {@link Locator} constants is a page.
 * Its name is the simple class name, or the value of {@link Page @Page}.
 */
public final class PageRegistry {

    public static final String PAGES_PACKAGE_KEY = "pages.package";

    private static final Map<String, PageRegistry> CACHE = new ConcurrentHashMap<>();

    private final String packages;
    private final Map<String, PageDefinition> pages;

    private PageRegistry(String packages, Map<String, PageDefinition> pages) {
        this.packages = packages;
        this.pages = Collections.unmodifiableMap(pages);
    }

    /** Registry for the packages configured in {@code pages.package}. */
    public static PageRegistry current() {
        String packages = ConfigManager.get().find(PAGES_PACKAGE_KEY).orElseThrow(() -> new PageException(
                "'" + PAGES_PACKAGE_KEY + "' is not set. Add it to your project's project.properties, e.g. "
                        + PAGES_PACKAGE_KEY + "=com.automation.projects.myapp.pages"));
        return forPackages(packages);
    }

    /** Registry for a comma-separated list of packages. Cached. */
    public static PageRegistry forPackages(String packages) {
        return CACHE.computeIfAbsent(packages.trim(), PageRegistry::scan);
    }

    private static PageRegistry scan(String packages) {
        ClassLoader loader = Thread.currentThread().getContextClassLoader();
        Map<String, PageDefinition> found = new TreeMap<>();
        List<String> list = Arrays.stream(packages.split(",")).map(String::trim).filter(s -> !s.isEmpty()).toList();
        for (String pkg : list) {
            for (Class<?> c : ClassScanner.classesIn(pkg, loader)) {
                if (c.isMemberClass() || c.isAnonymousClass() || c.isLocalClass() || c.isSynthetic()
                        || c.isInterface() || Modifier.isAbstract(c.getModifiers()) || c.getName().contains("$")) {
                    continue;
                }
                Page annotation = c.getAnnotation(Page.class);
                PageDefinition page = PageDefinition.of(annotation != null ? annotation.value() : c.getSimpleName(), c);
                if (page.elements().isEmpty() && annotation == null) {
                    continue;
                }
                PageDefinition clash = found.putIfAbsent(page.name(), page);
                if (clash != null) {
                    throw new PageException("Two page classes are named '" + page.name() + "': "
                            + clash.type().getName() + " and " + c.getName()
                            + ". Rename one, or give one a different name with @Page(\"...\").");
                }
            }
        }
        if (found.isEmpty()) {
            throw new PageException("No page classes found in " + list + ". Check '" + PAGES_PACKAGE_KEY
                    + "' and that the classes declare 'public static final Locator' constants.");
        }
        return new PageRegistry(packages, found);
    }

    /** Finds a page by its Gherkin name (exact, then case-insensitive). */
    public PageDefinition page(String name) {
        String wanted = name.trim();
        PageDefinition page = pages.get(wanted);
        if (page != null) {
            return page;
        }
        List<PageDefinition> ci = pages.values().stream().filter(p -> p.name().equalsIgnoreCase(wanted)).toList();
        if (ci.size() == 1) {
            return ci.get(0);
        }
        throw new PageException("Page '" + wanted + "' not found in " + packages + ". Available pages: "
                + String.join(", ", pages.keySet()));
    }

    public Collection<PageDefinition> pages() {
        return pages.values();
    }

    @Override
    public String toString() {
        return pages.values().stream().map(PageDefinition::toString).collect(Collectors.joining(", "));
    }
}
