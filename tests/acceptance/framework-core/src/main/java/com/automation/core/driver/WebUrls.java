package com.automation.core.driver;

import com.automation.core.config.ConfigException;

/** Builds the URL for {@code I open "..."}: absolute URLs are used as-is, paths go after {@code web.baseUrl}. */
public final class WebUrls {

    private WebUrls() {}

    /**
     * {@code resolve("http://localhost:3000/app/", "/login")} → {@code http://localhost:3000/app/login}.
     *
     * @param baseUrl {@code web.baseUrl}, may be null when {@code target} is absolute
     */
    public static String resolve(String baseUrl, String target) {
        String t = target == null ? "" : target.trim();
        if (t.matches("(?i)[a-z][a-z0-9+.-]*://.*")) {
            return t;
        }
        if (baseUrl == null || baseUrl.isBlank()) {
            throw new ConfigException("'" + t + "' is relative, but web.baseUrl is not set. Set web.baseUrl "
                    + "(e.g. in projects/<project>/project.properties or -Dweb.baseUrl=...), or open a full URL.");
        }
        String base = baseUrl.trim().replaceAll("/+$", "");
        if (t.isEmpty() || t.equals("/")) {
            return base + "/";
        }
        return base + (t.startsWith("/") || t.startsWith("?") || t.startsWith("#") ? "" : "/") + t;
    }
}
