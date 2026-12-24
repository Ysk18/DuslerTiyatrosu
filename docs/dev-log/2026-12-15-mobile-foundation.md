# Mobile foundation: visual tests, splash and icon generators

**Where:** `apps/mobile/dart_test.yaml`, `apps/mobile/test/visual/`, `apps/mobile/pubspec.yaml`
(`flutter_launcher_icons`, `flutter_native_splash`), `apps/mobile/android/app/src/main/res/`,
`apps/mobile/ios/Runner/` (frontend rebuild, Task 3).

## A tag's `skip` also skips `--tags`

`dart_test.yaml` keeps the screenshot tests out of a plain `flutter test`. `exclude_tags: visual`
cannot be overridden from the command line (`--tags visual` then matches nothing), and
`include_tags: "!visual"` is combined with `--tags` into `!visual && visual`. What works is a
`skip` on the tag, and `--run-skipped` to run them:

```sh
flutter test --tags visual --run-skipped
```

**Rule:** run the visual tests with both flags; without `--run-skipped` they are all reported as
skipped.

## The splash generator rewrites more than the splash

`dart run flutter_native_splash:create` re-indents the whole `ios/Runner/Info.plist` (its only
real change is `UIStatusBarHidden = false`, the default) and `flutter_launcher_icons` sets
`ASSETCATALOG_COMPILER_GENERATE_SWIFT_ASSET_SYMBOL_EXTENSIONS = AppIcon` in `project.pbxproj`.
Both were reverted to keep the diff to the images. The generators also leave `NormalTheme` on
the light `?android:colorBackground`, which flashes white between the splash and the first
frame; it is `#0D0A0A` (surface-0) in all four `styles.xml`.

**Rule:** after running a generator, revert those two files and check
`NormalTheme` again (`apps/mobile/CLAUDE.md`, "Splash and icon").
