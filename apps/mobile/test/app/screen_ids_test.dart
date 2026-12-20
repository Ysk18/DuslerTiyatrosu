import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/test_id.dart';

void main() {
  test('every screen id is a mobile design ID and used once', () {
    for (final id in ScreenIds.all) {
      expect(isValidTestId(id), isTrue, reason: id);
      expect(id, matches(RegExp(r'^M-[A-Z]+-\d{2}$')), reason: id);
    }
    expect(ScreenIds.all.toSet().length, ScreenIds.all.length);
    expect(isValidTestId(ScreenIds.removedUsers), isTrue);
  });

  test(
    'every mobile screen of design/screen-map.md is listed, with its name',
    () {
      final map = File('../../design/screen-map.md').readAsStringSync();
      final designed = RegExp(r'\|\s*\[(M-[A-Z]+-\d{2})\]')
          .allMatches(map)
          .map((match) => match.group(1)!)
          .toSet();
      expect(designed, hasLength(71));
      expect(ScreenIds.all.toSet(), designed);
      expect(ScreenIds.names.keys.toSet(), designed);
    },
  );
}
