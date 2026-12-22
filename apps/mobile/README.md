# Mobile app

The Solaris app for iOS and Android, built with Flutter 3.47.9. Rules for contributors are in
`CLAUDE.md` next to this file.

## In the dev container

The container has Flutter, so tests, lints and code generation work there:

```bash
cd apps/mobile
flutter test
flutter analyze
```

## On a simulator or phone (host)

Simulators and phones are on your own machine, so running the app needs Flutter there:

1. Install Flutter 3.47.9 ([flutter.dev](https://docs.flutter.dev/get-started/install)), with
   Xcode for iOS or Android Studio for Android. Check with `flutter doctor`.
2. Start the backend in the dev container: `yarn dev` (proxy on http://localhost:8080).
3. On the host, in `apps/mobile`: `flutter pub get`, then `flutter run`.

Debug builds reach the dev proxy without settings: the Android emulator as `10.0.2.2:8080`,
the iOS simulator as `localhost:8080`. For a phone, or for staging, pass the address:

```bash
flutter run --dart-define=API_BASE_URL=https://<staging address>
```

Release builds need an `https://` `API_BASE_URL` (and `WEB_BASE_URL`, when set): the app refuses to
start with a plain `http://` address.
