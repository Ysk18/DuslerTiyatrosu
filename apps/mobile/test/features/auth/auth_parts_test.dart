import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/features/auth/auth_parts.dart';

void main() {
  test('formatWait: m:ss under an hour, h:mm:ss above', () {
    expect(formatWait(const Duration(seconds: 65)), '1:05');
    expect(formatWait(const Duration(minutes: 59, seconds: 59)), '59:59');
    expect(formatWait(const Duration(hours: 4)), '4:00:00');
    expect(
      formatWait(const Duration(hours: 1, minutes: 2, seconds: 3)),
      '1:02:03',
    );
  });
}
