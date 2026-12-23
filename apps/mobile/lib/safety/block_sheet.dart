import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../app/app_scope.dart';
import '../app/not_found_screen.dart';
import '../app/screen_ids.dart';
import '../core/api/api_error.dart';
import '../design/bottom_sheet.dart';
import '../design/button.dart';
import '../design/toast.dart';
import '../theme/solaris_theme.dart';

const _id = ScreenIds.blockSheet;

/// How a block sheet ended.
enum BlockResult {
  /// The user is blocked: the caller leaves the blocked user's content (close their cinema,
  /// drop their review or message from the list).
  blocked,
  cancelled,

  /// The account does not exist (any more); the "not found" screen is already open.
  notFound,
}

/// M-SAFETY-01 Block sheet (FR-02.6): asks "Block @{username}?", blocks with
/// `PUT /api/users/me/blocks/{userId}` and shows "@{username} is blocked". The answer is the
/// same for every existing account, so nothing here can tell that the other side blocked you;
/// an account that is gone opens M-SYSTEM-01. Call it from any screen that shows a user.
Future<BlockResult> showBlockSheet(
  BuildContext context, {
  required String userId,
  required String username,
}) async {
  final result = await showSolarisSheet<BlockResult>(
    context: context,
    // A swipe would close it past PopScope while the request runs; Cancel and back still work.
    enableDrag: false,
    builder: (context) => _BlockSheet(userId: userId, username: username),
  );
  if (!context.mounted) return result ?? BlockResult.cancelled;
  switch (result) {
    case BlockResult.blocked:
      showToast(context, '@$username is blocked');
    case BlockResult.notFound:
      // Returns at once; the "not found" screen stays until the user goes back.
      unawaited(
        Navigator.of(context).push(
          MaterialPageRoute<void>(builder: (context) => const NotFoundScreen()),
        ),
      );
    case BlockResult.cancelled || null:
      break;
  }
  return result ?? BlockResult.cancelled;
}

class _BlockSheet extends StatefulWidget {
  const _BlockSheet({required this.userId, required this.username});

  final String userId;
  final String username;

  @override
  State<_BlockSheet> createState() => _BlockSheetState();
}

class _BlockSheetState extends State<_BlockSheet> {
  bool _busy = false;
  String? _error;
  DateTime? _waitUntil;

  Future<void> _block() async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await AppScope.of(context).api.users.block(userId: widget.userId);
      if (mounted) Navigator.of(context).pop(BlockResult.blocked);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      if (failure.status == 404) {
        Navigator.of(context).pop(BlockResult.notFound);
        return;
      }
      setState(() {
        _busy = false;
        if (failure.code == 'rate_limited') {
          _waitUntil = DateTime.now().add(
            failure.retryAfter ?? const Duration(seconds: 60),
          );
        } else {
          // The web's words (W-SAFETY-02, #146) for every other failure.
          _error = "Couldn't send. Try again.";
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return PopScope(
      canPop: !_busy,
      child: SolarisBottomSheet(
        id: _id,
        title: 'Block @${widget.username}?',
        text:
            "They can't contact you or see your cinema while signed in, and you won't see "
            'theirs. In a group room, its owner and room moderators still see your messages '
            "there. They won't be told. You can unblock them later in Settings → Blocked users.",
        content: _error == null
            ? null
            : Text(
                _error!,
                style: context.type.bodyM.copyWith(color: colors.dangerText),
              ),
        actions: [
          Button(
            id: '$_id.block',
            label: 'Block',
            icon: Symbols.block_rounded,
            variant: ButtonVariant.destructive,
            loading: _busy,
            rateLimitedUntil: _waitUntil,
            expand: true,
            onPressed: _block,
          ),
          Button.secondary(
            id: '$_id.cancel',
            label: 'Cancel',
            expand: true,
            autofocus: true,
            onPressed: _busy
                ? null
                : () => Navigator.of(context).pop(BlockResult.cancelled),
          ),
        ],
      ),
    );
  }
}
