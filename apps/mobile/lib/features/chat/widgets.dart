/// Small pieces the chat screens share: room tiles, unread counters, day separators and the
/// rows of the info and member lists.
library;

import 'dart:async';
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';

/// A room's square tile with its initials, in a colour of its own (like C-AVATAR's).
class RoomTile extends StatelessWidget {
  const RoomTile({
    super.key,
    required this.name,
    this.size = SolarisSize.touchMin,
  });

  final String name;
  final double size;

  @override
  Widget build(BuildContext context) {
    final hue =
        (name.codeUnits.fold<int>(7, (a, c) => (a * 31 + c) & 0xffff)) % 360;
    final background = HSLColor.fromAHSL(
      1,
      hue.toDouble(),
      0.32,
      0.42,
    ).toColor();
    return ExcludeSemantics(
      child: Container(
        width: size,
        height: size,
        alignment: Alignment.center,
        decoration: BoxDecoration(
          color: background,
          borderRadius: BorderRadius.circular(
            size > 56 ? SolarisRadius.l : SolarisRadius.m,
          ),
        ),
        child: Text(
          initials(name),
          style: context.type.displayS.copyWith(
            fontSize: size * 0.42,
            height: 1,
            color: context.colors.accentOnFill,
          ),
        ),
      ),
    );
  }
}

/// The tile of a room, or the other person's avatar (their photo, [other]) for a conversation.
class RoomAvatar extends StatelessWidget {
  const RoomAvatar({
    super.key,
    required this.kind,
    required this.name,
    this.other,
    this.size = SolarisSize.touchMin,
  });

  final api.RoomKind kind;
  final String name;
  final api.ChatUser? other;
  final double size;

  @override
  Widget build(BuildContext context) => kind == api.RoomKind.direct
      ? ChatAvatar(
          name: name,
          username: other?.username,
          photoVersion: other?.photoVersion,
          size: size,
        )
      : RoomTile(name: name, size: size);
}

/// The photos already asked for, per API client (one app), so a timeline asks once per
/// author: at most [_photosKept] of them.
final _photos = Expando<Map<String, Future<Uint8List?>>>('chat photos');
const _photosKept = 200;

Future<Uint8List?> _photoOf(
  api.SolarisApi client,
  String username,
  String version,
) {
  final cache = _photos[client] ??= <String, Future<Uint8List?>>{};
  final key = '$username?v=$version';
  final known = cache[key];
  if (known != null) return known;
  if (cache.length >= _photosKept) cache.remove(cache.keys.first);
  return cache[key] = client.profile
      .photo(username: username, v: version)
      .then<Uint8List?>(Uint8List.fromList)
      .catchError((Object _) => null);
}

/// A chat user's round avatar (C-AVATAR): their profile photo when the server gives a
/// `photo_version` (BG-CHAT-01, UI-095, UI-196), read with the session's token at
/// `/api/profiles/{username}/photo?v=…` because the photo follows the profile's privacy;
/// the initials while it loads, without a version (none, hidden from me, or the contract
/// placeholder) and when it cannot be read.
class ChatAvatar extends StatefulWidget {
  const ChatAvatar({
    super.key,
    required this.name,
    this.username,
    this.photoVersion,
    this.size = SolarisSize.avatarM,
  });

  /// Where the initials and the colour come from.
  final String name;
  final String? username;
  final String? photoVersion;
  final double size;

  /// The avatar of [user]: their initials, or their photo.
  static ChatAvatar of(
    api.ChatUser user, {
    double size = SolarisSize.avatarM,
  }) => ChatAvatar(
    name: user.username,
    username: user.username,
    photoVersion: user.photoVersion,
    size: size,
  );

  @override
  State<ChatAvatar> createState() => _ChatAvatarState();
}

class _ChatAvatarState extends State<ChatAvatar> {
  Uint8List? _bytes;
  String? _asked;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _fetch();
  }

  @override
  void didUpdateWidget(ChatAvatar old) {
    super.didUpdateWidget(old);
    if (old.photoVersion != widget.photoVersion ||
        old.username != widget.username) {
      _fetch();
    }
  }

  void _fetch() {
    final username = widget.username;
    final version = widget.photoVersion;
    if (username == null || version == null) {
      _asked = null;
      _bytes = null;
      return;
    }
    final key = '$username?v=$version';
    if (key == _asked) return;
    _asked = key;
    _bytes = null;
    final scope = AppScope.maybeOf(context);
    if (scope == null) return;
    unawaited(
      _photoOf(scope.api, username, version).then((bytes) {
        if (mounted && _asked == key) setState(() => _bytes = bytes);
      }),
    );
  }

  @override
  Widget build(BuildContext context) {
    final initials = Avatar(name: widget.name, size: widget.size);
    final bytes = _bytes;
    if (bytes == null) return initials;
    return ExcludeSemantics(
      child: ClipOval(
        child: Image.memory(
          bytes,
          width: widget.size,
          height: widget.size,
          fit: BoxFit.cover,
          gaplessPlayback: true,
          errorBuilder: (_, _, _) => initials,
        ),
      ),
    );
  }
}

/// The kind of a room as a small icon: lock (private), globe (public), person (conversation).
class KindIcon extends StatelessWidget {
  const KindIcon({super.key, required this.kind, this.size = 16});

  final api.RoomKind kind;
  final double size;

  @override
  Widget build(BuildContext context) => Icon(
    switch (kind) {
      api.RoomKind.private => Symbols.lock_rounded,
      api.RoomKind.public => Symbols.public_rounded,
      api.RoomKind.direct => Symbols.person_rounded,
    },
    size: size,
    color: context.colors.textSecondary,
    semanticLabel: switch (kind) {
      api.RoomKind.private => 'Private',
      api.RoomKind.public => 'Public',
      api.RoomKind.direct => 'Conversation',
    },
  );
}

/// The unread count of a room row: a red pill ("3", "99+").
class UnreadPill extends StatelessWidget {
  const UnreadPill({
    super.key,
    this.id,
    required this.count,
    this.quiet = false,
    this.muted = false,
  });

  final String? id;
  final int count;

  /// On a selected tab: the same pill, but on the raised surface.
  final bool quiet;

  /// A muted room's counter: grey, and it counts in no total (BG-CHAT-12).
  final bool muted;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      id,
      Semantics(
        label: muted ? '$count unread, muted' : '$count unread',
        excludeSemantics: true,
        child: Container(
          constraints: const BoxConstraints(minWidth: 22, minHeight: 22),
          padding: const EdgeInsets.symmetric(
            horizontal: SolarisSpacing.s1 + 2,
          ),
          decoration: BoxDecoration(
            color: muted ? colors.surface3 : colors.accentFill,
            borderRadius: BorderRadius.circular(SolarisRadius.full),
          ),
          child: Center(
            widthFactor: 1,
            heightFactor: 1,
            child: Text(
              badgeCount(count),
              style: context.type.labelM.copyWith(
                color: muted ? colors.textSecondary : colors.accentOnFill,
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// "TODAY", "MON 9 NOV": the chip between days in a timeline.
class DayChip extends StatelessWidget {
  const DayChip({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
      child: Center(
        child: Semantics(
          header: true,
          child: Container(
            padding: const EdgeInsets.symmetric(
              horizontal: SolarisSpacing.s3,
              vertical: SolarisSpacing.s1 + 1,
            ),
            decoration: BoxDecoration(
              color: colors.surface1,
              borderRadius: BorderRadius.circular(SolarisRadius.full),
            ),
            child: Text(
              text.toUpperCase(),
              style: context.type.monoS.copyWith(color: colors.textSecondary),
            ),
          ),
        ),
      ),
    );
  }
}

/// "MODERATORS": a mono eyebrow above a group of rows.
class SectionLabel extends StatelessWidget {
  const SectionLabel(this.text, {super.key});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(
      0,
      SolarisSpacing.s4,
      0,
      SolarisSpacing.s2,
    ),
    child: Semantics(
      header: true,
      child: Text(
        text.toUpperCase(),
        semanticsLabel: text,
        style: context.type.monoS.copyWith(color: context.colors.textSecondary),
      ),
    ),
  );
}

/// A grouped card of rows (Members, Invite codes, …) as on M-CHAT-07.
class RowGroup extends StatelessWidget {
  const RowGroup({super.key, required this.children});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return Container(
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
        color: colors.surface1,
        borderRadius: BorderRadius.circular(SolarisRadius.l),
      ),
      child: Column(
        children: [
          for (final (index, child) in children.indexed) ...[
            if (index > 0) Divider(height: 1, color: colors.outlineSubtle),
            child,
          ],
        ],
      ),
    );
  }
}

/// One row of a [RowGroup]: an icon, a label, an optional value and a chevron.
class InfoRow extends StatelessWidget {
  const InfoRow({
    super.key,
    this.id,
    required this.icon,
    required this.label,
    this.value,
    this.onTap,
    this.danger = false,
    this.chevron = true,
  });

  final String? id;
  final IconData icon;
  final String label;
  final String? value;
  final VoidCallback? onTap;
  final bool danger;
  final bool chevron;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final color = danger ? colors.dangerText : colors.textPrimary;
    return withTestId(
      id,
      Semantics(
        button: true,
        child: InkWell(
          onTap: onTap,
          child: ConstrainedBox(
            constraints: const BoxConstraints(minHeight: 56),
            child: Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s4,
              ),
              child: Row(
                children: [
                  Icon(
                    icon,
                    size: 22,
                    color: danger ? colors.dangerText : colors.textSecondary,
                  ),
                  const SizedBox(width: SolarisSpacing.s4),
                  Expanded(
                    child: Text(
                      label,
                      style: (danger ? type.titleM : type.bodyL).copyWith(
                        color: color,
                      ),
                    ),
                  ),
                  if (value != null) ...[
                    Text(
                      value!,
                      style: type.bodyM.copyWith(color: colors.textSecondary),
                    ),
                    const SizedBox(width: SolarisSpacing.s2),
                  ],
                  if (chevron && !danger)
                    Icon(
                      Symbols.chevron_right_rounded,
                      size: 20,
                      color: colors.textTertiary,
                    ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// A screen that is only a "not found": the hidden, gone and missing rooms (M-SYSTEM-01 inside
/// the chat screen's own id, so the route still answers with its screen).
class RoomNotFound extends StatelessWidget {
  const RoomNotFound({super.key, required this.screenId});

  final String screenId;

  void _home(BuildContext context) => GoRouter.of(context).go(Paths.home);

  void _back(BuildContext context) {
    final navigator = Navigator.of(context);
    if (navigator.canPop()) {
      navigator.pop();
    } else {
      _home(context);
    }
  }

  @override
  Widget build(BuildContext context) => SolarisScaffold(
    id: screenId,
    appBar: const SolarisAppBar(),
    scrollable: false,
    body: NotFound(
      id: ScreenIds.notFound,
      onBack: () => _back(context),
      onHome: () => _home(context),
    ),
  );
}

/// The loading rows of a list.
class RowsLoading extends StatelessWidget {
  const RowsLoading({super.key, this.rows = 4});

  final int rows;

  @override
  Widget build(BuildContext context) => Column(
    children: [
      for (var i = 0; i < rows; i++)
        const Padding(
          padding: EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
          child: Skeleton.row(),
        ),
    ],
  );
}

/// The message a reply answers, as I may see it now (BG-CHAT-11): its author and the start of
/// its text, "Spoiler", "Message deleted" or "This message is unavailable". No frame draws a
/// jump to the original, so it is not a link.
class ReplyQuote extends StatelessWidget {
  const ReplyQuote({super.key, this.id, required this.reply});

  final String? id;
  final api.ReplyView reply;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final author = reply.author;
    final List<Widget> lines = switch (reply.state) {
      api.ReplyState.text => [
        if (author != null)
          Text(
            author.username,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: type.labelM.copyWith(color: colors.textSecondary),
          ),
        if (reply.spoiler ?? false)
          Text('Spoiler', style: type.bodyM.copyWith(color: colors.spoilerText))
        else
          Text(
            reply.preview ?? '',
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: type.bodyM.copyWith(color: colors.textTertiary),
          ),
      ],
      api.ReplyState.deleted || api.ReplyState.unavailable => [
        Text(
          reply.state == api.ReplyState.deleted
              ? 'Message deleted'
              : 'This message is unavailable',
          style: type.bodyM.copyWith(
            color: colors.textTertiary,
            fontStyle: FontStyle.italic,
          ),
        ),
      ],
    };
    return withTestId(
      id,
      Container(
        padding: const EdgeInsets.fromLTRB(
          SolarisSpacing.s3,
          SolarisSpacing.s1 + 2,
          SolarisSpacing.s3,
          SolarisSpacing.s1 + 2,
        ),
        decoration: BoxDecoration(
          color: colors.surface1,
          borderRadius: BorderRadius.circular(SolarisRadius.m),
          border: Border(
            left: BorderSide(color: colors.outlineStrong, width: 3),
          ),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          mainAxisSize: MainAxisSize.min,
          children: lines,
        ),
      ),
    );
  }
}

/// "Replying to selin" with the start of the message over the composer, and Cancel reply
/// (BG-CHAT-11, M-CHAT-10.chat-message-long-press).
class ReplyBar extends StatelessWidget {
  const ReplyBar({
    super.key,
    required this.id,
    required this.author,
    required this.text,
    required this.onCancel,
  });

  final String id;
  final String author;
  final String text;
  final VoidCallback onCancel;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return withTestId(
      id,
      Container(
        margin: const EdgeInsets.fromLTRB(
          SolarisSpacing.s4,
          SolarisSpacing.s2,
          SolarisSpacing.s4,
          0,
        ),
        padding: const EdgeInsets.only(left: SolarisSpacing.s3),
        decoration: BoxDecoration(
          color: colors.surface1,
          borderRadius: BorderRadius.circular(SolarisRadius.m),
          border: Border(left: BorderSide(color: colors.accentFill, width: 3)),
        ),
        child: Row(
          children: [
            Icon(Symbols.reply_rounded, size: 20, color: colors.textTertiary),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    'Replying to $author',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: type.labelM.copyWith(color: colors.textSecondary),
                  ),
                  Text(
                    text,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: type.bodyM.copyWith(color: colors.textTertiary),
                  ),
                ],
              ),
            ),
            withTestId(
              '$id.cancel',
              IconButton(
                tooltip: 'Cancel reply',
                onPressed: onCancel,
                icon: Icon(Symbols.close_rounded, color: colors.textSecondary),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
