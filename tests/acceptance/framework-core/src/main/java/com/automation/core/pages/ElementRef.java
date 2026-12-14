package com.automation.core.pages;

import com.automation.core.config.Platform;
import org.openqa.selenium.By;

/**
 * An element named in a step, resolved to its page and locator.
 *
 * <p>{@code "LOGIN_BUTTON"} is looked up on the current page; {@code "HomePage.MENU"} on the named
 * page without changing the current page.
 */
public record ElementRef(PageDefinition page, String key, Locator locator) {

    public static ElementRef resolve(String reference) {
        String ref = reference.trim();
        int dot = ref.indexOf('.');
        PageDefinition page;
        String key;
        if (dot > 0 && dot < ref.length() - 1) {
            page = PageRegistry.current().page(ref.substring(0, dot));
            key = ref.substring(dot + 1);
        } else {
            page = CurrentPage.require();
            key = ref;
        }
        return of(page, key);
    }

    /** Looks {@code key} up on {@code page} with a helpful error if it does not exist. */
    public static ElementRef of(PageDefinition page, String key) {
        Locator locator = page.element(key).orElseThrow(() -> new PageException("'" + key
                + "' is not an element of " + page.name() + ". Elements: " + String.join(", ", page.elements().keySet())
                + ". If it is on another page, switch with: I use \"<Page>\" page"));
        return new ElementRef(page, key, locator);
    }

    /** The Appium locator, or a clear error if the constant has no value yet for this platform. */
    public By by(Platform platform) {
        if (!locator.isAssigned(platform)) {
            throw new PageException(label() + " has no locator value yet for " + platform.key()
                    + ". Fill it in " + page.type().getName() + ".");
        }
        try {
            return locator.toBy(platform);
        } catch (IllegalStateException e) {
            throw new PageException(label() + ": " + e.getMessage(), e);
        }
    }

    /** {@code LoginPage.LOGIN_BUTTON}. */
    public String label() {
        return page.name() + "." + key;
    }
}
