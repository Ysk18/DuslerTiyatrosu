package com.automation.core.config;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Properties;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

class PathResolverTest {

    @TempDir
    Path temp;

    @Test
    void findsRootByWalkingUpFromNestedFolder() throws IOException {
        Path root = makeRoot("repo");
        Path nested = Files.createDirectories(root.resolve("projects/demo/src/test"));

        assertThat(PathResolver.detectRoot(new Properties(), Map.of(), nested)).isEqualTo(root.toRealPath());
    }

    @Test
    void systemPropertyWinsOverWorkingDirectory() throws IOException {
        Path preferred = makeRoot("preferred");
        Path other = makeRoot("other");
        Properties sys = new Properties();
        sys.setProperty(PathResolver.ROOT_PROPERTY, preferred.toString());

        assertThat(PathResolver.detectRoot(sys, Map.of(), other)).isEqualTo(preferred.toRealPath());
    }

    @Test
    void environmentVariableIsUsed() throws IOException {
        Path root = makeRoot("from-env");
        Path elsewhere = Files.createDirectories(temp.resolve("elsewhere"));

        assertThat(PathResolver.detectRoot(new Properties(), Map.of(PathResolver.ROOT_ENV, root.toString()), elsewhere))
                .isEqualTo(root.toRealPath());
    }

    @Test
    void failsWithHelpWhenNoRootFound() throws IOException {
        Path elsewhere = Files.createDirectories(temp.resolve("no-root-here"));

        assertThatThrownBy(() -> PathResolver.detectRoot(new Properties(), Map.of(), elsewhere))
                .isInstanceOf(ConfigException.class)
                .hasMessageContaining(PathResolver.MARKER)
                .hasMessageContaining(PathResolver.ROOT_ENV);
    }

    @Test
    void resolvesRelativeAbsoluteAndHomePaths() {
        PathResolver resolver = new PathResolver(temp);

        assertThat(resolver.resolve("apps/app.apk")).isEqualTo(temp.resolve("apps/app.apk"));
        assertThat(resolver.resolve("apps/../apps/app.apk")).isEqualTo(temp.resolve("apps/app.apk"));
        Path absolute = temp.resolve("x/app.apk").toAbsolutePath();
        assertThat(resolver.resolve(absolute.toString())).isEqualTo(absolute);
        assertThat(resolver.resolve("~/app.apk")).isEqualTo(Path.of(System.getProperty("user.home"), "app.apk"));
    }

    @Test
    void infersProjectFromModuleFolder() throws IOException {
        Path root = makeRoot("repo");
        Path module = Files.createDirectories(root.resolve("projects/shop-app/src"));

        assertThat(PathResolver.inferProject(root, module)).contains("shop-app");
        assertThat(PathResolver.inferProject(root, root)).isEmpty();
        assertThat(PathResolver.inferProject(root, root.resolve("projects"))).isEmpty();
    }

    private Path makeRoot(String name) throws IOException {
        Path root = temp.resolve(name);
        Path marker = root.resolve(PathResolver.MARKER);
        Files.createDirectories(marker.getParent());
        Files.writeString(marker, "platform=android\n");
        return root;
    }
}
