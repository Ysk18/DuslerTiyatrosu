import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';
import 'blue_tick.dart';
import 'ids.dart';
import 'links.dart';
import 'match_badge.dart';

/// Two letters for an avatar: the first letters of the first two words of the name
/// ("Deniz Aydın" → DA, `reel_talk_99` → RT), else its first two letters.
String initialsOf(String name) {
  final words = name
      .split(RegExp(r'[\s_]+'))
      .where(
        (word) =>
            word.isNotEmpty && RegExp(r'^\p{L}', unicode: true).hasMatch(word),
      )
      .toList();
  if (words.length >= 2) {
    return (words[0].characters.first + words[1].characters.first)
        .toUpperCase();
  }
  final letters = name.replaceAll(RegExp(r'[\s_]'), '').characters;
  return letters.take(2).toString().toUpperCase();
}

/// A round avatar: the photo, or the initials on a colour that stays the same for a person.
class Avatar extends StatelessWidget {
  const Avatar({
    super.key,
    required this.name,
    this.username,
    this.photoUrl,
    this.size = SolarisSize.avatarM,
  });

  /// The display name or username the initials come from, and the colour without a [username].
  final String name;

  /// The user the colour belongs to: give it wherever [name] may be a display name, so a person
  /// has one colour on every screen.
  final String? username;
  final String? photoUrl;
  final double size;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    // A hue per person, at the lightness of the design's avatars (oklch 0.52 0.1 h).
    final hue =
        ((username ?? name).codeUnits.fold<int>(
          7,
          (a, c) => (a * 31 + c) & 0xffff,
        )) %
        360;
    final background = HSLColor.fromAHSL(
      1,
      hue.toDouble(),
      0.32,
      0.42,
    ).toColor();
    final initials = Center(
      child: Text(
        initialsOf(name),
        style: context.type.labelL.copyWith(
          fontSize: size * 0.36,
          height: 1,
          fontWeight: FontWeight.w700,
          fontVariations: const [FontVariation('wght', 700)],
          color: colors.accentOnFill,
        ),
      ),
    );
    final url = photoUrl;
    return ExcludeSemantics(
      child: SizedBox.square(
        dimension: size,
        child: ClipOval(
          child: ColoredBox(
            color: background,
            child: url == null
                ? initials
                : Image.network(
                    url,
                    fit: BoxFit.cover,
                    width: size,
                    height: size,
                    errorBuilder: (_, _, _) => initials,
                  ),
          ),
        ),
      ),
    );
  }
}

/// The sizes of C-USER-CHIP.
enum UserChipSize { s, m, l }

/// C-USER-CHIP: avatar and name, with the blue tick, a role badge ("OWNER", "ROOM MOD") or a
/// match badge. It is always a [UserLink] to the user's cinema unless [link] is false (the
/// signed-in user's own header). Screen readers hear the name with "verified".
class UserChip extends StatelessWidget {
  const UserChip({
    super.key,
    this.id,
    required this.username,
    this.displayName,
    this.photoUrl,
    this.size = UserChipSize.m,
    this.verified = false,
    this.role,
    this.matchPercent,
    this.subtitle,
    this.link = true,
    this.fill = false,
  });

  final String? id;
  final String username;

  /// The name shown; the username when there is none.
  final String? displayName;
  final String? photoUrl;
  final UserChipSize size;
  final bool verified;

  /// A role badge after the name ("OWNER", "ROOM MOD", "MOD").
  final String? role;
  final int? matchPercent;

  /// The line under the name; `@username` by default on M and L.
  final String? subtitle;
  final bool link;

  /// Takes the row's width, with the match badge at its end (a column of badges).
  final bool fill;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final name = displayName ?? username;
    final (
      double avatar,
      TextStyle nameStyle,
      double tick,
      double gap,
    ) = switch (size) {
      UserChipSize.s => (
        SolarisSize.avatarS - 4,
        type.labelL,
        14.0,
        SolarisSpacing.s2,
      ),
      UserChipSize.m => (
        SolarisSize.avatarM,
        type.labelL.copyWith(fontSize: type.titleM.fontSize! - 2),
        16.0,
        SolarisSpacing.s3 - 2,
      ),
      UserChipSize.l => (
        SolarisSize.avatarL,
        type.displayM,
        26.0,
        SolarisSpacing.s4,
      ),
    };
    final sub = subtitle ?? (size == UserChipSize.s ? null : '@$username');
    final roleText = role;
    final nameRow = Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Flexible(
          child: Text(
            size == UserChipSize.l ? name.toUpperCase() : name,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: nameStyle,
          ),
        ),
        if (verified) ...[
          const SizedBox(width: SolarisSpacing.s1),
          BlueTick(size: tick),
        ],
        if (roleText != null) ...[
          const SizedBox(width: SolarisSpacing.s1 + 2),
          RoleBadge(text: roleText),
        ],
      ],
    );
    final text = Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: size == UserChipSize.l
          ? CrossAxisAlignment.center
          : CrossAxisAlignment.start,
      children: [
        nameRow,
        if (sub != null)
          Text(
            sub,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: type.bodyM.copyWith(color: colors.textTertiary),
          ),
      ],
    );
    final percent = matchPercent;
    final Widget chip = size == UserChipSize.l
        ? Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Avatar(
                name: name,
                username: username,
                photoUrl: photoUrl,
                size: avatar,
              ),
              SizedBox(height: gap),
              text,
              if (percent != null) ...[
                const SizedBox(height: SolarisSpacing.s2),
                MatchBadge(percent: percent),
              ],
            ],
          )
        : Row(
            mainAxisSize: fill ? MainAxisSize.max : MainAxisSize.min,
            children: [
              Avatar(
                name: name,
                username: username,
                photoUrl: photoUrl,
                size: avatar,
              ),
              SizedBox(width: gap),
              Flexible(fit: fill ? FlexFit.tight : FlexFit.loose, child: text),
              if (percent != null) ...[
                const SizedBox(width: SolarisSpacing.s2),
                MatchBadge(percent: percent),
              ],
            ],
          );
    final spoken = [
      name,
      if (verified) 'verified',
      ?roleText?.toLowerCase(),
      if (percent != null) '$percent percent match',
    ].join(', ');
    if (!link) {
      return withTestId(
        id,
        Semantics(label: spoken, excludeSemantics: true, child: chip),
      );
    }
    return UserLink(
      id: id,
      username: username,
      label: '$spoken. Open cinema',
      child: ConstrainedBox(
        constraints: const BoxConstraints(minHeight: SolarisSize.touchMin),
        child: Align(
          widthFactor: fill ? null : 1,
          heightFactor: 1,
          alignment: AlignmentDirectional.centerStart,
          child: chip,
        ),
      ),
    );
  }
}

/// A small role label after a name ("OWNER", "ROOM MOD", "MOD").
class RoleBadge extends StatelessWidget {
  const RoleBadge({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 1),
      decoration: BoxDecoration(
        color: colors.accentContainer,
        borderRadius: BorderRadius.circular(SolarisRadius.xs),
      ),
      child: Text(
        text.toUpperCase(),
        style: context.type.monoS.copyWith(color: colors.accentText),
      ),
    );
  }
}
