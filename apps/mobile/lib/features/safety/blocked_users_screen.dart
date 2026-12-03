import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/users/models/blocked_user.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../auth/auth_parts.dart' show SubmitButton;
import '../catalog/parts.dart' show LoadFailed;
import 'safety_parts.dart';

const _id = ScreenIds.blockedUsers;

/// The test id element of a user's row: usernames are `[a-z0-9_]`, ids are kebab case.
String rowKey(String username) => username.replaceAll('_', '-');

/// M-SAFETY-03 Blocked users (FR-02.7), from the settings hub: who I blocked, newest first, 50 a
/// page (`GET /api/users/me/blocks?page=`), and Unblock with a confirmation
/// (`DELETE /api/users/me/blocks/{id}`). The other user is not told either way.
class BlockedUsersScreen extends StatefulWidget {
  const BlockedUsersScreen({super.key});

  @override
  State<BlockedUsersScreen> createState() => _BlockedUsersScreenState();
}

class _BlockedUsersScreenState extends State<BlockedUsersScreen> {
  final _users = <BlockedUser>[];
  int _page = 0;
  bool _more = true;
  bool _loading = false;
  bool _failed = false;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      _loadMore();
    }
  }

  Future<void> _loadMore() async {
    if (_loading || !_more) return;
    setState(() {
      _loading = true;
      _failed = false;
    });
    try {
      final page = await AppScope.of(context).api.users
          .blockedUsers(page: _page + 1);
      if (!mounted) return;
      setState(() {
        _page = page.page;
        _more = page.hasMore;
        // A user unblocked meanwhile may shift a row onto the next page: never show one twice.
        final known = {for (final user in _users) user.id};
        _users.addAll(page.items.where((user) => !known.contains(user.id)));
        _loading = false;
      });
    } on DioException {
      if (mounted) {
        setState(() {
          _loading = false;
          _failed = true;
        });
      }
    }
  }

  Future<void> _unblock(BlockedUser user) async {
    final confirmed = await showModalBottomSheet<bool>(
      context: context,
      isScrollControlled: true,
      builder: (context) => _UnblockSheet(username: user.username),
    );
    if (confirmed != true || !mounted) return;
    try {
      await AppScope.of(context).api.users.unblock(userId: user.id);
      if (!mounted) return;
      setState(() => _users.removeWhere((other) => other.id == user.id));
      showToast(context, '@${user.username} is unblocked');
    } on DioException catch (error) {
      if (mounted) showToast(context, ApiError.from(error).message);
    }
  }

  @override
  Widget build(BuildContext context) {
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(title: const Text('Blocked users')),
        body: _body(),
      ),
    );
  }

  Widget _body() {
    if (_users.isEmpty) {
      if (_failed) return LoadFailed(screenId: _id, retry: _loadMore);
      if (_loading || _more) {
        return const Center(child: CircularProgressIndicator());
      }
      return const _Empty();
    }
    final text = Theme.of(context).textTheme;
    return ListView.builder(
      itemCount: _users.length + 2,
      itemBuilder: (context, index) {
        if (index == 0) {
          return Padding(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            child: Text(
              "People you block can't see your cinema, reviews or messages, and you won't see "
              "theirs. They aren't told.",
              style: text.bodyMedium?.copyWith(
                color: context.palette.textSecondary,
              ),
            ),
          );
        }
        if (index == _users.length + 1) return _footer();
        return _row(_users[index - 1]);
      },
    );
  }

  /// Loads the next page once the end of the list is built.
  Widget _footer() {
    if (_failed) {
      return Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        child: LoadFailed(screenId: _id, retry: _loadMore),
      );
    }
    if (!_more) return const SizedBox(height: SolarisSpacing.s8);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) _loadMore();
    });
    return const Padding(
      padding: EdgeInsets.all(SolarisSpacing.s4),
      child: Center(child: CircularProgressIndicator()),
    );
  }

  Widget _row(BlockedUser user) {
    final key = '$_id.row.${rowKey(user.username)}';
    final text = Theme.of(context).textTheme;
    return TestId(
      key,
      child: ListTile(
        leading: InitialsAvatar(username: user.username),
        title: Text('@${user.username}', style: text.bodyLarge),
        subtitle: Text(
          'Blocked ${formatDay(user.blockedAt)}',
          style: text.bodySmall?.copyWith(color: context.palette.textSecondary),
        ),
        trailing: TestId(
          '$key.unblock',
          child: OutlinedButton(
            onPressed: () => _unblock(user),
            child: const Text('Unblock'),
          ),
        ),
      ),
    );
  }
}

/// M-SAFETY-03.empty.
class _Empty extends StatelessWidget {
  const _Empty();

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    return TestId(
      '$_id.empty',
      child: Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s8),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(
              Icons.shield_outlined,
              size: SolarisSpacing.s12,
              color: palette.textTertiary,
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Text('No one blocked', style: text.titleMedium),
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              'If someone bothers you, you can block them from their cinema or from a message.',
              style: text.bodyMedium?.copyWith(color: palette.textSecondary),
              textAlign: TextAlign.center,
            ),
          ],
        ),
      ),
    );
  }
}

/// M-SAFETY-03.unblock-confirmation. Pops `true` to unblock.
class _UnblockSheet extends StatelessWidget {
  const _UnblockSheet({required this.username});

  final String username;

  @override
  Widget build(BuildContext context) => SafetySheet(
    id: '$_id.unblock-confirmation',
    title: 'Unblock @$username?',
    // copy.md also says "Earlier matches, conversations and match requests won't come back.";
    // identity spec §24 brings matches and requests back on unblock, so that sentence is left
    // out until Emre confirms the wording.
    text:
        "They'll be able to find your cinema and contact you again, as your privacy settings "
        'allow.',
    children: [
      SubmitButton(
        id: '$_id.unblock-confirm',
        label: 'Unblock',
        onPressed: () => Navigator.of(context).pop(true),
      ),
      SheetButton(
        id: '$_id.unblock-cancel',
        label: 'Cancel',
        onPressed: () => Navigator.of(context).pop(false),
      ),
    ],
  );
}
