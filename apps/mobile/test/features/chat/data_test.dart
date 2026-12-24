import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/design.dart' show initialsOf;
import 'package:solaris/features/chat/data.dart';

void main() {
  test('room tiles use the one initials rule of the app (UI-196)', () {
    for (final name in [
      'reel_talk_99',
      'Slow Cinema Club',
      'deniz',
      'Kadıköy Film Club',
    ]) {
      expect(initials(name), initialsOf(name), reason: name);
    }
    expect(initials('reel_talk_99'), 'RT');
    expect(initials('   '), '?');
  });
}
