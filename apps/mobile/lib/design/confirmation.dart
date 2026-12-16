import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import 'bottom_sheet.dart';
import 'button.dart';

/// C-CONFIRMATION on mobile: a sheet with the question as the title ("Block @deniz?"), the
/// plain consequence and two buttons, the verb first ([destructive] uses the outlined destructive
/// style of the frames, RR-020) and Cancel (secondary), which has the focus first; its focus
/// ring shows only for keyboards. Returns `true` only for the verb.
///
/// Test ids: the sheet [id], the verb `<id>.<confirmElement>`, Cancel `<id>.<cancelElement>`;
/// [confirmId] and [cancelId] replace those two when a screen already has its own ids
/// (`M-ACCOUNT-01.log-out-everywhere`).
Future<bool> showConfirmation(
  BuildContext context, {
  String? id,
  required String title,
  required String text,
  required String confirmLabel,
  IconData? confirmIcon,
  bool destructive = true,
  String cancelLabel = 'Cancel',
  String confirmElement = 'confirm',
  String cancelElement = 'cancel',
  String? confirmId,
  String? cancelId,
}) async {
  final answer = await showSolarisSheet<bool>(
    context: context,
    builder: (sheet) => SolarisBottomSheet(
      id: id,
      title: title,
      text: text,
      actions: [
        Button(
          id: confirmId ?? (id == null ? null : '$id.$confirmElement'),
          label: confirmLabel,
          icon: confirmIcon,
          variant: destructive
              ? ButtonVariant.destructive
              : ButtonVariant.primary,
          expand: true,
          onPressed: () => Navigator.of(sheet).pop(true),
        ),
        Button.secondary(
          id: cancelId ?? (id == null ? null : '$id.$cancelElement'),
          label: cancelLabel,
          expand: true,
          autofocus: true,
          onPressed: () => Navigator.of(sheet).pop(false),
        ),
      ],
    ),
  );
  return answer ?? false;
}

/// "Leave without saving?" for a form with unsaved input: `true` leaves.
Future<bool> confirmDiscard(
  BuildContext context, {
  String? id,
  String? fields,
}) => showConfirmation(
  context,
  id: id,
  title: 'Leave without saving?',
  text: fields == null
      ? 'Your changes will be lost.'
      : 'You changed your $fields. Your changes will be lost.',
  confirmLabel: 'Leave',
  cancelLabel: 'Keep editing',
  confirmElement: 'leave',
  cancelElement: 'keep-editing',
);

/// A form that asks "Leave without saving?" ([confirmDiscard], `<id>.discard`) when Back, Close or
/// the system's back would drop what was typed ([dirty]); Leave pops the screen, or goes to
/// [fallback] when it was opened as the first page (UI-184).
class DiscardGuard extends StatelessWidget {
  const DiscardGuard({
    super.key,
    required this.id,
    required this.dirty,
    required this.fallback,
    required this.child,
  });

  /// The screen's id: the sheet is `<id>.discard`.
  final String id;
  final bool dirty;
  final String fallback;
  final Widget child;

  Future<void> _leave(BuildContext context) async {
    if (!await confirmDiscard(context, id: '$id.discard')) return;
    if (!context.mounted) return;
    final navigator = Navigator.of(context);
    if (navigator.canPop()) {
      navigator.pop();
    } else {
      GoRouter.maybeOf(context)?.go(fallback);
    }
  }

  @override
  Widget build(BuildContext context) => PopScope(
    canPop: !dirty,
    onPopInvokedWithResult: (didPop, _) {
      if (!didPop) unawaited(_leave(context));
    },
    child: child,
  );
}
