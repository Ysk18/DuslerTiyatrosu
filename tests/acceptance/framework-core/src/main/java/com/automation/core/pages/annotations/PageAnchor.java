package com.automation.core.pages.annotations;

import java.lang.annotation.ElementType;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;

/**
 * Marks the element that proves a page is on screen. Used by {@code I should be on "X" page},
 * which waits until this element is visible. At most one per page.
 */
@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.FIELD)
public @interface PageAnchor {}
