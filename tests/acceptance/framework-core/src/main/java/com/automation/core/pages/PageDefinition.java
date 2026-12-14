package com.automation.core.pages;

import com.automation.core.pages.annotations.PageAnchor;
import java.lang.reflect.Field;
import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;

/**
 * A page class read by reflection: its Gherkin name, its {@link Locator} constants (including
 * constants inherited from a base page class) and its optional {@link PageAnchor}.
 */
public final class PageDefinition {

    private final String name;
    private final Class<?> type;
    private final Map<String, Locator> elements;
    private final String anchor;

    private PageDefinition(String name, Class<?> type, Map<String, Locator> elements, String anchor) {
        this.name = name;
        this.type = type;
        this.elements = Collections.unmodifiableMap(elements);
        this.anchor = anchor;
    }

    static PageDefinition of(String name, Class<?> type) {
        Map<String, Locator> elements = new LinkedHashMap<>();
        String anchor = null;

        // Base classes first, so a subclass can redefine an element or the anchor.
        List<Class<?>> hierarchy = new ArrayList<>();
        for (Class<?> c = type; c != null && c != Object.class; c = c.getSuperclass()) {
            hierarchy.add(0, c);
        }
        for (Class<?> c : hierarchy) {
            List<String> anchors = new ArrayList<>();
            for (Field f : c.getDeclaredFields()) {
                int m = f.getModifiers();
                if (!Modifier.isStatic(m) || !Locator.class.equals(f.getType())) {
                    continue;
                }
                if (!Modifier.isPublic(m) || !Modifier.isFinal(m)) {
                    throw new PageException(type.getName() + "." + f.getName()
                            + " must be declared 'public static final Locator'");
                }
                Locator locator;
                try {
                    locator = (Locator) f.get(null);
                } catch (IllegalAccessException e) {
                    throw new PageException("Cannot read " + type.getName() + "." + f.getName(), e);
                }
                if (locator == null) {
                    throw new PageException(type.getName() + "." + f.getName()
                            + " is null; use Locator.accessibilityId(\"\") as a placeholder");
                }
                elements.put(f.getName(), locator);
                if (f.isAnnotationPresent(PageAnchor.class)) {
                    anchors.add(f.getName());
                }
            }
            if (anchors.size() > 1) {
                throw new PageException(c.getName() + " has more than one @PageAnchor: " + anchors);
            }
            if (!anchors.isEmpty()) {
                anchor = anchors.get(0);
            }
        }
        return new PageDefinition(name, type, elements, anchor);
    }

    public String name() {
        return name;
    }

    public Class<?> type() {
        return type;
    }

    /** Element keys (constant names) in declaration order. */
    public Map<String, Locator> elements() {
        return elements;
    }

    public Optional<Locator> element(String key) {
        return Optional.ofNullable(elements.get(key));
    }

    public Optional<String> anchor() {
        return Optional.ofNullable(anchor);
    }

    @Override
    public String toString() {
        return name + " (" + type.getName() + ")";
    }
}
