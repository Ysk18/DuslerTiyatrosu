package com.automation.core.driver;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import com.automation.core.config.ConfigException;
import org.junit.jupiter.api.Test;

class WebUrlsTest {

    @Test
    void pathIsAppendedToBaseUrl() {
        assertThat(WebUrls.resolve("http://localhost:3000", "/login")).isEqualTo("http://localhost:3000/login");
        assertThat(WebUrls.resolve("http://localhost:3000/", "login")).isEqualTo("http://localhost:3000/login");
        assertThat(WebUrls.resolve("https://host/app/", "/users?id=1")).isEqualTo("https://host/app/users?id=1");
        assertThat(WebUrls.resolve("https://host/app", "?tab=2")).isEqualTo("https://host/app?tab=2");
        assertThat(WebUrls.resolve("https://host/app", "/")).isEqualTo("https://host/app/");
    }

    @Test
    void absoluteUrlIsUsedAsIs() {
        assertThat(WebUrls.resolve("http://localhost:3000", "https://example.com/x")).isEqualTo("https://example.com/x");
        assertThat(WebUrls.resolve(null, "file:///tmp/page.html")).isEqualTo("file:///tmp/page.html");
    }

    @Test
    void relativePathWithoutBaseUrlFails() {
        assertThatThrownBy(() -> WebUrls.resolve(" ", "/login"))
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining("web.baseUrl");
    }
}
