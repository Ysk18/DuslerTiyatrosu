import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

/// The bundled fonts (SIL Open Font License 1.1) and their license files.
const _licenses = {
  'Big Shoulders Display': 'assets/fonts/big-shoulders-display/OFL.txt',
  'Instrument Sans': 'assets/fonts/instrument-sans/OFL.txt',
  'IBM Plex Mono': 'assets/fonts/ibm-plex-mono/OFL.txt',
};

/// Adds the licenses of the bundled fonts to the app's license page, as the OFL requires.
void registerFontLicenses() {
  LicenseRegistry.addLicense(() async* {
    for (final MapEntry(key: font, value: path) in _licenses.entries) {
      yield LicenseEntryWithLineBreaks([
        font,
      ], await rootBundle.loadString(path));
    }
  });
}
