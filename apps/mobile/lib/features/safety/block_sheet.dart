import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../auth/auth_parts.dart' show Countdown, SubmitButton, formatWait;
import '../system/not_found_screen.dart';
import 'safety_parts.dart';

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
  final result = await showModalBottomSheet<BlockResult>(
    context: context,
    isScrollControlled: true,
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
  final _wait = Countdown();
  bool _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _wait.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _wait.dispose();
    super.dispose();
  }

  Future<void> _block() async {
    if (_busy || _wait.running) return;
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
          _wait.start(failure.retryAfter ?? const Duration(seconds: 60));
        } else {
          // The web's words (W-SAFETY-02, #146) for every other failure.
          _error = "Couldn't send. Try again.";
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final waiting = _wait.running;
    return PopScope(
      canPop: !_busy,
      child: SafetySheet(
        id: _id,
        title: 'Block @${widget.username}?',
        text:
            "They won't see your cinema or messages, and you won't see theirs. They won't be "
            'told. You can unblock them later in Settings → Blocked users.',
        children: [
          if (_error != null)
            Text(
              _error!,
              style: Theme.of(context).textTheme.bodyMedium
                  ?.copyWith(color: context.palette.dangerText),
            ),
          SubmitButton(
            id: '$_id.block',
            label: waiting
                ? 'Try again in ${formatWait(_wait.remaining)}'
                : 'Block',
            icon: Icons.block,
            destructive: true,
            busy: _busy,
            onPressed: waiting ? null : _block,
          ),
          SheetButton(
            id: '$_id.cancel',
            label: 'Cancel',
            onPressed: _busy
                ? null
                : () => Navigator.of(context).pop(BlockResult.cancelled),
          ),
          const SizedBox(height: SolarisSpacing.s1),
        ],
      ),
    );
  }
}
