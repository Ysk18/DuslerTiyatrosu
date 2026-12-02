package com.automation.core.pages;

import java.util.Optional;

/**
 * The page selected by the last {@code I use "X" page} step, per thread (so parallel scenarios
 * never share it). Reset before every scenario.
 */
public final class CurrentPage {

    private static final ThreadLocal<PageDefinition> CURRENT = new ThreadLocal<>();

    private CurrentPage() {}

    public static void set(PageDefinition page) {
        CURRENT.set(page);
    }

    public static Optional<PageDefinition> get() {
        return Optional.ofNullable(CURRENT.get());
    }

    public static PageDefinition require() {
        PageDefinition page = CURRENT.get();
        if (page == null) {
            throw new PageException("No page selected yet. Start the scenario with a step like: "
                    + "Given I use \"LoginPage\" page");
        }
        return page;
    }

    public static void clear() {
        CURRENT.remove();
    }
}
