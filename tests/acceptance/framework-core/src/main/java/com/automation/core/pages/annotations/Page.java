package com.automation.core.pages.annotations;

import java.lang.annotation.ElementType;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;

/**
 * Optional: gives a page class the name used in Gherkin ({@code I use "Login" page}).
 * Without it the page name is the simple class name ({@code LoginPage}). Needed only to rename a
 * page or to resolve two classes with the same simple name in different sub-packages.
 */
@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.TYPE)
public @interface Page {
    String value();
}
