import 'package:flutter/material.dart';

import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

const _months = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec',
];

/// An absolute date as the design writes it ("3 Nov 2026"), in the device's time zone.
String formatDay(DateTime time) {
  final local = time.toLocal();
  return '${local.day} ${_months[local.month - 1]} ${local.year}';
}

/// Two letters for an avatar: the first letters of the first two words of a username
/// (`reel_talk_99` → RT), else its first two letters.
String initialsOf(String username) {
  final words = username
      .split('_')
      .where((word) => word.isNotEmpty && RegExp('^[a-z]').hasMatch(word))
      .toList();
  if (words.length >= 2) return (words[0][0] + words[1][0]).toUpperCase();
  final letters = username.replaceAll('_', '');
  return letters
      .substring(0, letters.length < 2 ? letters.length : 2)
      .toUpperCase();
}

/// A round avatar with a user's initials, for lists without photos.
class InitialsAvatar extends StatelessWidget {
  const InitialsAvatar({super.key, required this.username});

  final String username;

  @override
  Widget build(BuildContext context) => CircleAvatar(
    radius: SolarisSize.avatarM / 2,
    backgroundColor: context.palette.surface3,
    foregroundColor: context.palette.textPrimary,
    child: Text(
      initialsOf(username),
      style: Theme.of(context).textTheme.labelLarge,
    ),
  );
}

/// The body of a safety bottom sheet: optional icon, title, text, then [children] (fields and
/// buttons, stacked full width). The root carries [id].
class SafetySheet extends StatelessWidget {
  const SafetySheet({
    super.key,
    required this.id,
    required this.title,
    this.subtitle,
    this.text,
    this.icon,
    this.iconColor,
    this.children = const [],
  });

  final String id;
  final String title;
  final String? subtitle;
  final String? text;
  final IconData? icon;
  final Color? iconColor;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context).textTheme;
    final palette = context.palette;
    return TestId(
      id,
      child: Padding(
        padding: EdgeInsets.only(
          bottom: MediaQuery.viewInsetsOf(context).bottom,
        ),
        child: SafeArea(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(SolarisSpacing.s6),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                if (icon != null) ...[
                  Icon(
                    icon,
                    size: SolarisSpacing.s10,
                    color: iconColor ?? palette.textSecondary,
                  ),
                  const SizedBox(height: SolarisSpacing.s3),
                ],
                Text(title, style: theme.titleLarge),
                if (subtitle != null) ...[
                  const SizedBox(height: SolarisSpacing.s1),
                  Text(
                    subtitle!,
                    style: theme.bodyMedium?.copyWith(
                      color: palette.textSecondary,
                    ),
                  ),
                ],
                if (text != null) ...[
                  const SizedBox(height: SolarisSpacing.s2),
                  Text(
                    text!,
                    style: theme.bodyMedium?.copyWith(
                      color: palette.textSecondary,
                    ),
                  ),
                ],
                const SizedBox(height: SolarisSpacing.s4),
                for (final child in children) ...[
                  child,
                  const SizedBox(height: SolarisSpacing.s2),
                ],
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// A secondary full-width button ("Cancel", "Done", "Close").
class SheetButton extends StatelessWidget {
  const SheetButton({
    super.key,
    required this.id,
    required this.label,
    required this.onPressed,
  });

  final String id;
  final String label;
  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) => TestId(
    id,
    child: OutlinedButton(onPressed: onPressed, child: Text(label)),
  );
}

/// Shows [text] as a toast, replacing the one on screen.
void showToast(BuildContext context, String text) {
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(text)));
}
