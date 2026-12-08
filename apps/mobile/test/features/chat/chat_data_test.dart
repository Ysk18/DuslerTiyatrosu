import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/features/chat/chat_data.dart';

void main() {
  test('invite codes: capitals, no spaces or dash, at most 8', () {
    expect(normalizeInviteCode(' k7q2-m9xa '), 'K7Q2M9XA');
    expect(normalizeInviteCode('K7Q2 M9XA EXTRA'), 'K7Q2M9XA');
    expect(showInviteCode('K7Q2M9XA'), 'K7Q2-M9XA');
    expect(showInviteCode('K7Q2'), 'K7Q2');
    expect(showInviteCode('K7Q2M'), 'K7Q2-M');
  });

  test('a code-shaped clipboard is found; other text is not', () {
    expect(inviteCodeIn('Join with code K7Q2-M9XA. Valid'), 'K7Q2M9XA');
    expect(inviteCodeIn('k7q2m9xa'), 'K7Q2M9XA');
    // 0, 1, I and O are not in the code alphabet.
    expect(inviteCodeIn('K7Q2-M9X0'), isNull);
    expect(inviteCodeIn('hello'), isNull);
    expect(inviteCodeIn(null), isNull);
  });

  test('names, initials and numbers', () {
    expect(initialsOf('Moda Night Owls'), 'MN');
    expect(initialsOf('selin'), 'SE');
    expect(initialsOf('İTÜ Sinema'), 'İS');
    expect(grouped(2034), '2,034');
    expect(grouped(999), '999');
    expect(roomName(name: 'Slow Cinema Club'), 'Slow Cinema Club');
    expect(
      roomName(
        other: const ChatUser(id: 'u', username: 'selin', verified: false),
      ),
      'selin',
    );
    expect(roomName(), 'Private conversation');
    expect(kindLabel(RoomKind.direct), 'Private conversation');
  });
}
