import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../catalog/parts.dart' show LoadFailed;
import '../system/not_found_screen.dart';
import 'chat_data.dart';

/// A room or person as initials: rounded square for rooms, circle for people (design, M-CHAT-01).
class ChatAvatar extends StatelessWidget {
  const ChatAvatar({
    super.key,
    required this.name,
    this.person = false,
    this.size = SolarisSize.avatarM,
  });

  final String name;
  final bool person;
  final double size;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return ExcludeSemantics(
      child: Container(
        width: size,
        height: size,
        alignment: Alignment.center,
        decoration: BoxDecoration(
          color: palette.surface3,
          borderRadius: BorderRadius.circular(
            person ? SolarisRadius.full : SolarisRadius.s,
          ),
        ),
        child: Text(
          initialsOf(name),
          style: SolarisText.labelM.copyWith(color: palette.textPrimary),
        ),
      ),
    );
  }
}

/// A name with the blue tick of verified accounts (FR-03.4).
class NameWithTick extends StatelessWidget {
  const NameWithTick({
    super.key,
    required this.name,
    required this.verified,
    this.style,
  });

  final String name;
  final bool verified;
  final TextStyle? style;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisSize: MainAxisSize.min,
    children: [
      Flexible(
        child: Text(name, style: style, overflow: TextOverflow.ellipsis),
      ),
      if (verified) ...[
        const SizedBox(width: SolarisSpacing.s1),
        Icon(
          Icons.verified,
          size: SolarisSpacing.s4,
          color: context.palette.verifiedTick,
          semanticLabel: 'Verified',
        ),
      ],
    ],
  );
}

/// A chat user's name with the tick.
class ChatUserName extends StatelessWidget {
  const ChatUserName({super.key, required this.user, this.style});

  final ChatUser user;
  final TextStyle? style;

  @override
  Widget build(BuildContext context) =>
      NameWithTick(name: user.username, verified: user.verified, style: style);
}

/// An empty list or room: icon, title, text and an optional button (`<screen>.empty-action`).
class ChatEmpty extends StatelessWidget {
  const ChatEmpty({
    super.key,
    required this.screenId,
    required this.icon,
    required this.title,
    required this.text,
    this.action,
    this.actionIcon,
    this.onAction,
  });

  final String screenId;
  final IconData icon;
  final String title;
  final String text;
  final String? action;
  final IconData? actionIcon;
  final VoidCallback? onAction;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    return Padding(
      padding: const EdgeInsets.all(SolarisSpacing.s6),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, size: SolarisSpacing.s12, color: palette.textTertiary),
          const SizedBox(height: SolarisSpacing.s3),
          Text(title, style: theme.titleLarge, textAlign: TextAlign.center),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            text,
            style: theme.bodyMedium?.copyWith(color: palette.textSecondary),
            textAlign: TextAlign.center,
          ),
          if (action != null && onAction != null) ...[
            const SizedBox(height: SolarisSpacing.s5),
            TestId(
              '$screenId.empty-action',
              child: FilledButton.icon(
                onPressed: onAction,
                icon: Icon(actionIcon),
                label: Text(action!),
              ),
            ),
          ],
        ],
      ),
    );
  }
}

/// Shows [text] in a toast at the bottom (copy.md "Toast" rows).
void showToast(BuildContext context, String text) {
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(text)));
}

/// A two-button confirmation sheet (copy.md "Confirmation" rows): `true` when confirmed.
/// The buttons are `<screenId>.confirm` and `<screenId>.cancel`.
Future<bool> confirmSheet(
  BuildContext context, {
  required String screenId,
  required String title,
  required String text,
  required String confirm,
  String cancel = 'Cancel',
}) async {
  final answer = await showModalBottomSheet<bool>(
    context: context,
    showDragHandle: true,
    builder: (context) {
      final palette = context.palette;
      final theme = Theme.of(context).textTheme;
      return SafeArea(
        child: Padding(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            0,
            SolarisSpacing.s4,
            SolarisSpacing.s4,
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(title, style: theme.titleLarge),
              const SizedBox(height: SolarisSpacing.s2),
              Text(
                text,
                style: theme.bodyMedium?.copyWith(color: palette.textSecondary),
              ),
              const SizedBox(height: SolarisSpacing.s5),
              TestId(
                '$screenId.confirm',
                child: OutlinedButton(
                  style: OutlinedButton.styleFrom(
                    foregroundColor: palette.dangerText,
                    side: BorderSide(color: palette.dangerText),
                  ),
                  onPressed: () => Navigator.of(context).pop(true),
                  child: Text(confirm),
                ),
              ),
              const SizedBox(height: SolarisSpacing.s2),
              TestId(
                '$screenId.cancel',
                child: TextButton(
                  onPressed: () => Navigator.of(context).pop(false),
                  child: Text(cancel),
                ),
              ),
            ],
          ),
        ),
      );
    },
  );
  return answer ?? false;
}

/// Where a screen that loads from the API is.
enum LoadStatus { loading, ready, failed, notFound }

/// The status a failed call answered, or `null` for a failure without one.
int? statusOf(Object error) =>
    error is DioException ? ApiError.from(error).status : null;

/// The loading, failed and not-found states of a chat screen; [ready] builds the rest. A room
/// the viewer cannot see answers `404` and shows "not found", like a room that does not exist.
class LoadStates extends StatelessWidget {
  const LoadStates({
    super.key,
    required this.screenId,
    required this.title,
    required this.status,
    required this.retry,
    required this.ready,
  });

  final String screenId;
  final String title;
  final LoadStatus status;
  final VoidCallback retry;
  final WidgetBuilder ready;

  @override
  Widget build(BuildContext context) => switch (status) {
    LoadStatus.notFound => const NotFoundScreen(),
    LoadStatus.ready => TestId(screenId, child: ready(context)),
    LoadStatus.loading => TestId(
      screenId,
      child: Scaffold(
        appBar: AppBar(title: Text(title)),
        body: const Center(child: CircularProgressIndicator()),
      ),
    ),
    LoadStatus.failed => TestId(
      screenId,
      child: Scaffold(
        appBar: AppBar(title: Text(title)),
        body: LoadFailed(screenId: screenId, retry: retry),
      ),
    ),
  };
}
