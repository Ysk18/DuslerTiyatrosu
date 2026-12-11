import java.io.FileInputStream
import java.util.Properties

plugins {
    id("com.android.application")
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

// The release key (WBS-16.8, SEC-MOB-09): android/key.properties names the keystore and its
// passwords. Both are git-ignored and kept off the repository; scripts/mobile-release.sh refuses
// to build without them. Without the file a release build is signed with the debug key, so
// `flutter run --release` still works on a developer's phone.
val releaseKeyFile = rootProject.file("key.properties")
val releaseKey = Properties().apply {
    if (releaseKeyFile.exists()) FileInputStream(releaseKeyFile).use { load(it) }
}

// A missing entry names itself instead of failing with a bare null (#213 review).
fun releaseKeyValue(name: String): String =
    requireNotNull(releaseKey.getProperty(name)) { "$name is missing in android/key.properties" }

// `flutter build apk --release` without the script and without the key still works, signed with
// the debug key: say so, since such an APK cannot update one signed with the release key.
if (!releaseKeyFile.exists()) {
    gradle.taskGraph.whenReady {
        if (allTasks.any { it.name.contains("Release") }) {
            logger.warn(
                "Release build signed with the DEBUG key: android/key.properties is missing " +
                    "(use scripts/mobile-release.sh, SEC-MOB-09).",
            )
        }
    }
}

android {
    namespace = "app.solaris.solaris"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        // TODO: Specify your own unique Application ID (https://developer.android.com/studio/build/application-id.html).
        applicationId = "app.solaris.solaris"
        // You can update the following values to match your application needs.
        // For more information, see: https://flutter.dev/to/review-gradle-config.
        minSdk = flutter.minSdkVersion
        targetSdk = flutter.targetSdkVersion
        // Uses the version code from pubspec.yaml. When using split APKs, 1000 * ABI_VERSION
        // is added automatically by Flutter. (https://developer.android.com/studio/build/configure-apk-splits#configure-APK-versions)
        // You can force using the value of versionCode by specifying the `-P force-version-code-ignoring-abi=true`
        // flag during build.
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    signingConfigs {
        if (releaseKeyFile.exists()) {
            create("release") {
                keyAlias = releaseKeyValue("keyAlias")
                keyPassword = releaseKeyValue("keyPassword")
                storeFile = file(releaseKeyValue("storeFile"))
                storePassword = releaseKeyValue("storePassword")
            }
        }
    }

    buildTypes {
        release {
            signingConfig =
                if (releaseKeyFile.exists()) {
                    signingConfigs.getByName("release")
                } else {
                    signingConfigs.getByName("debug")
                }
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}
