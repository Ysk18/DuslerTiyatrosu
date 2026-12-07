package com.automation.projects.solaris.hooks;

import com.automation.core.config.ConfigManager;
import com.automation.core.data.TestData;
import io.cucumber.java.After;
import io.cucumber.java.Scenario;
import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Duration;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Makes the private-cinema owner's profile public again when a scenario tagged
 * {@code @resets-privacy} fails halfway. The scenario sets it back itself at its end, so a passing
 * run makes no extra call (and no extra login, which counts against {@code login_per_ip}). Without
 * this, an interrupted run leaves the seed account private and later scenarios fail.
 *
 * <p>Goes through the API ({@code POST /api/auth/login}, {@code PATCH /api/users/me/privacy}), not
 * the browser, so it also works when the browser is the thing that broke.
 */
public class PrivacyResetHook {

    private static final Pattern ACCESS_TOKEN = Pattern.compile("\"access_token\"\\s*:\\s*\"([^\"]+)\"");
    private static final Duration TIMEOUT = Duration.ofSeconds(10);

    @After(value = "@resets-privacy", order = 100)
    public void makeProfilePublicAgain(Scenario scenario) {
        if (!scenario.isFailed()) {
            return;
        }
        String base = ConfigManager.get().find("web.baseUrl").orElse("").replaceAll("/+$", "");
        String email = TestData.resolve("${profile.privateOwnerEmail}");
        String password = TestData.resolve("${profile.password}");
        try {
            HttpClient http = HttpClient.newBuilder().connectTimeout(TIMEOUT).build();
            HttpResponse<String> login = http.send(
                    HttpRequest.newBuilder(URI.create(base + "/api/auth/login"))
                            .timeout(TIMEOUT)
                            .header("Content-Type", "application/json")
                            .header("X-Client", "mobile")
                            .POST(HttpRequest.BodyPublishers.ofString(
                                    "{\"email\":" + json(email) + ",\"password\":" + json(password) + "}"))
                            .build(),
                    HttpResponse.BodyHandlers.ofString());
            Matcher token = ACCESS_TOKEN.matcher(login.body());
            if (login.statusCode() != 200 || !token.find()) {
                scenario.log("Privacy reset: login answered " + login.statusCode()
                        + "; set the profile of " + email + " back to Public by hand.");
                return;
            }
            HttpResponse<String> change = http.send(
                    HttpRequest.newBuilder(URI.create(base + "/api/users/me/privacy"))
                            .timeout(TIMEOUT)
                            .header("Content-Type", "application/json")
                            .header("Authorization", "Bearer " + token.group(1))
                            .method("PATCH", HttpRequest.BodyPublishers.ofString("{\"profile\":\"public\"}"))
                            .build(),
                    HttpResponse.BodyHandlers.ofString());
            scenario.log("Privacy reset: profile of " + email + " set to public (HTTP " + change.statusCode() + ").");
        } catch (IOException | RuntimeException e) {
            scenario.log("Privacy reset failed (" + e.getClass().getSimpleName()
                    + "); set the profile of " + email + " back to Public by hand.");
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    /** A JSON string literal; the seed e-mail and password have no control characters. */
    private static String json(String value) {
        return "\"" + value.replace("\\", "\\\\").replace("\"", "\\\"") + "\"";
    }
}
