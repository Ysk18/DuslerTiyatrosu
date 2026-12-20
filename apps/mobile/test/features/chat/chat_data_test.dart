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

  MemberView m(String id, String name, RoomRole role) => MemberView(
    joinedAt: '2026-11-01T10:00:00Z',
    role: role,
    user: ChatUser(id: id, username: name, verified: false),
  );

  test('leaving: who becomes the owner, or that the room closes', () {
    final ece = m('1', 'ece', RoomRole.owner);
    final deniz = m('2', 'deniz', RoomRole.member);
    final selin = m('3', 'selin', RoomRole.moderator);
    final mert = m('4', 'mert', RoomRole.moderator);

    // The longest-standing room moderator, not the longest-standing member.
    expect(
      leaveText(RoomRole.owner, [ece, deniz, selin, mert], '1'),
      'selin will become the owner, as the longest-standing room moderator.',
    );
    expect(
      leaveText(RoomRole.owner, [ece, deniz], '1'),
      'deniz will become the owner, as the longest-standing member.',
    );
    expect(leaveText(RoomRole.owner, [ece], '1'), 'The room will be closed.');
    expect(
      leaveText(RoomRole.member, [ece, deniz], '2'),
      "You'll stop getting its messages.",
    );
  });

  test('the owner removes anyone else; a room moderator only members', () {
    expect(canRemove(RoomRole.owner, RoomRole.moderator), isTrue);
    expect(canRemove(RoomRole.owner, RoomRole.member), isTrue);
    expect(canRemove(RoomRole.owner, RoomRole.owner), isFalse);
    expect(canRemove(RoomRole.moderator, RoomRole.member), isTrue);
    expect(canRemove(RoomRole.moderator, RoomRole.moderator), isFalse);
    expect(canRemove(RoomRole.moderator, RoomRole.owner), isFalse);
    expect(canRemove(RoomRole.member, RoomRole.member), isFalse);
  });

  test('days left on a code, and the message it is shared with', () {
    final now = DateTime.utc(2026, 12, 3, 12);
    expect(validFor('2026-12-10T11:59:00Z', now), 'Valid for 6 more days');
    expect(validFor('2026-12-10T12:00:00Z', now), 'Valid for 7 more days');
    expect(validFor('2026-12-04T13:00:00Z', now), 'Valid for 1 more day');
    expect(validFor('2026-12-04T11:00:00Z', now), 'Valid for less than a day');
    expect(validFor('not a date', now), '');
    expect(
      inviteMessage('Moda Night Owls', 'K7Q2M9XA'),
      'Join "Moda Night Owls" on Solaris: open Rooms, choose Join with code '
      'and enter K7Q2-M9XA.',
    );
  });
}
