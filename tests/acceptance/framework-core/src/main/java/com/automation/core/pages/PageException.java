package com.automation.core.pages;

/** A page or element could not be found or is declared incorrectly. Messages say how to fix it. */
public class PageException extends RuntimeException {

    public PageException(String message) {
        super(message);
    }

    public PageException(String message, Throwable cause) {
        super(message, cause);
    }
}
