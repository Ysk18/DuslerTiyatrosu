import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Comparator;
import java.util.List;
import java.util.stream.Stream;

/**
 * Creates a new project from projects/_project-template. Works on Windows, macOS and Linux.
 *
 * <pre>
 *   java scripts/NewProject.java my-app
 * </pre>
 *
 * It copies the template to projects/my-app, renames the Java package to
 * com.automation.projects.myapp, and adds the module to the root pom.xml.
 */
public class NewProject {

    private static final String TEMPLATE_DIR = "projects/_project-template";
    private static final String TEMPLATE_PACKAGE = "com.automation.projects.template";

    public static void main(String[] args) throws IOException {
        if (args.length != 1 || !args[0].matches("[a-z][a-z0-9-]*")) {
            System.err.println("Usage: java scripts/NewProject.java <project-name>");
            System.err.println("  <project-name>: lower-case letters, digits and '-', starting with a letter (e.g. shop-app)");
            System.exit(1);
        }
        String name = args[0];
        String pkgSegment = name.replace("-", "");
        if (!javax.lang.model.SourceVersion.isName(pkgSegment)) {
            fail("'" + pkgSegment + "' is a reserved Java word and cannot be a package name; choose another project name.");
        }
        String pkg = "com.automation.projects." + pkgSegment;

        Path root = findRoot();
        Path template = root.resolve(TEMPLATE_DIR);
        Path target = root.resolve("projects").resolve(name);
        if (!Files.isDirectory(template)) {
            fail("Template not found: " + template);
        }
        if (Files.exists(target)) {
            fail("Project already exists: " + target);
        }

        copy(template, target);

        Path javaRoot = target.resolve("src/test/java");
        Path from = javaRoot.resolve(TEMPLATE_PACKAGE.replace('.', '/'));
        Path to = javaRoot.resolve(pkg.replace('.', '/'));
        Files.createDirectories(to.getParent());
        Files.move(from, to);

        try (Stream<Path> files = Files.walk(target)) {
            for (Path f : files.filter(Files::isRegularFile).toList()) {
                String text = Files.readString(f, StandardCharsets.UTF_8);
                String updated = text
                        .replace(TEMPLATE_PACKAGE, pkg)
                        .replace("<artifactId>project-template</artifactId>", "<artifactId>" + name + "</artifactId>")
                        .replace("TEMPLATE", name);
                if (!updated.equals(text)) {
                    Files.writeString(f, updated, StandardCharsets.UTF_8);
                }
            }
        }

        Path pom = root.resolve("pom.xml");
        String pomText = Files.readString(pom, StandardCharsets.UTF_8);
        String module = "<module>projects/" + name + "</module>";
        if (!pomText.contains(module)) {
            pomText = pomText.replace("    </modules>", "        " + module + "\n    </modules>");
            Files.writeString(pom, pomText, StandardCharsets.UTF_8);
        }

        System.out.println("Created projects/" + name + " (package " + pkg + ") and added it to pom.xml.");
        System.out.println();
        System.out.println("Next steps:");
        System.out.println("  1. Put your app in apps/" + name + ".apk (or edit projects/" + name + "/project.properties)");
        System.out.println("  2. Fill the locators in projects/" + name + "/src/test/java/" + pkg.replace('.', '/') + "/pages/");
        System.out.println("  3. Write scenarios in projects/" + name + "/src/test/resources/features/");
        System.out.println("  4. Run: mvn test -pl projects/" + name + " -am");
    }

    private static Path findRoot() {
        for (Path dir = Path.of("").toAbsolutePath(); dir != null; dir = dir.getParent()) {
            if (Files.isRegularFile(dir.resolve("config/framework.properties"))) {
                return dir;
            }
        }
        fail("Run this from inside the framework repository.");
        return null;
    }

    private static void copy(Path source, Path target) throws IOException {
        try (Stream<Path> paths = Files.walk(source)) {
            List<Path> all = paths.sorted(Comparator.naturalOrder()).toList();
            for (Path p : all) {
                Path rel = source.relativize(p);
                if (rel.startsWith("target")) {
                    continue;
                }
                Path dest = target.resolve(rel.toString());
                try {
                    if (Files.isDirectory(p)) {
                        Files.createDirectories(dest);
                    } else {
                        Files.copy(p, dest);
                    }
                } catch (IOException e) {
                    throw new UncheckedIOException(e);
                }
            }
        }
    }

    private static void fail(String message) {
        System.err.println(message);
        System.exit(1);
    }
}
