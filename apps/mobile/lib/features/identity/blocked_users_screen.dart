import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';

const _id = ScreenIds.blockedUsers;

/// Users per page of `GET /api/users/me/blocks` (identity spec, "Blocks, privacy levels and
/// suspensions").
const _pageSize = 50;

/// M-SAFETY-03 Blocked users (FR-02.7), from the settings hub: who I blocked, newest first, 50 a
/// page (`GET /api/users/me/blocks?page=`), and Unblock with a confirmation
/// (`DELETE /api/users/me/blocks/{id}`). The other user is not told either way. The names are
/// not links: a blocked user's cinema is hidden from me too.
class BlockedUsersScreen extends StatefulWidget {
  const BlockedUsersScreen({super.key});

  @override
  State<BlockedUsersScreen> createState() => _BlockedUsersScreenState();
}

class _BlockedUsersScreenState extends State<BlockedUsersScreen> {
  final _users = <BlockedUser>[];

  /// Users whose unblock is on its way: their button is off.
  final _unblocking = <String>{};

  /// The last page asked for, and whether it added anyone.
  int _lastPage = 0;
  bool _lastAdded = true;
  bool _more = true;
  bool _loading = false;
  bool _failed = false;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      unawaited(_loadMore());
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
          .blockedUsers(page: _nextPage());
      if (!mounted) return;
      setState(() {
        _lastPage = page.page;
        _more = page.hasMore;
        // Pages overlap after an unblock (asked again) or a new block elsewhere: once each.
        final known = {for (final user in _users) user.id};
        final added = page.items.where((user) => !known.contains(user.id));
        _lastAdded = added.isNotEmpty;
        _users.addAll(added);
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

  /// The page that holds the first user not loaded yet. Pages are offsets into what is still
  /// blocked, so after an unblock the next user has moved one place up: count the rows held, not
  /// the pages read. A page that added no one moves on, so the list cannot ask for it forever.
  int _nextPage() {
    final next = _users.length ~/ _pageSize + 1;
    return next <= _lastPage && !_lastAdded ? _lastPage + 1 : next;
  }

  Future<void> _unblock(BlockedUser user) async {
    final confirmed = await confirmSheet(
      context,
      sheetId: '$_id.unblock-confirmation',
      confirmId: '$_id.unblock-confirm',
      cancelId: '$_id.unblock-cancel',
      title: 'Unblock @${user.username}?',
      // Decision 6 (identity spec, "Blocks, privacy levels and suspensions"; copy.md in #146):
      // matches and requests come back on unblock, so nothing is said about them.
      text:
          "They'll be able to find your cinema and contact you again, as your privacy "
          'settings allow.',
      confirmLabel: 'Unblock',
      destructive: false,
    );
    if (!confirmed || !mounted) return;
    setState(() => _unblocking.add(user.id));
    try {
      await AppScope.of(context).api.users.unblock(userId: user.id);
      if (!mounted) return;
      setState(() => _users.removeWhere((other) => other.id == user.id));
      // Nobody left on the pages read, but more to read: no list end is there to ask.
      if (_users.isEmpty) unawaited(_loadMore());
      // M-SAFETY-03.unblocked.
      showToast(
        context,
        '@${user.username} is unblocked',
        id: '$_id.unblocked',
      );
    } on DioException {
      // The web's words (W-SAFETY-01, #146).
      if (mounted) {
        showToast(context, "Couldn't send. Try again.", kind: ToastKind.error);
      }
    } finally {
      if (mounted) setState(() => _unblocking.remove(user.id));
    }
  }

  @override
  Widget build(BuildContext context) => SolarisScaffold(
    id: _id,
    appBar: SolarisAppBar(
      id: _id,
      title: 'Blocked users',
      leading: AppBarLeading.back,
      onBack: () => leaveTo(context, Paths.settings),
    ),
    scrollable: false,
    body: _body(),
  );

  Widget _intro() => Padding(
    padding: const EdgeInsets.fromLTRB(
      SolarisSpacing.s4,
      SolarisSpacing.s2,
      SolarisSpacing.s4,
      SolarisSpacing.s4,
    ),
    child: Text(
      "People you block can't see your cinema, reviews or messages, and you won't see "
      "theirs. They aren't told.",
      style: context.type.bodyM.copyWith(color: context.colors.textSecondary),
    ),
  );

  Widget _body() {
    if (_users.isEmpty) {
      if (_failed) {
        return ErrorState(id: '$_id.load-failed', onRetry: _loadMore);
      }
      if (_loading || _more) {
        return const Center(child: CircularProgressIndicator());
      }
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _intro(),
          const Expanded(
            child: Center(
              child: SingleChildScrollView(
                padding: EdgeInsets.all(SolarisSpacing.s6),
                // M-SAFETY-03.empty: the web's sentence (#146) with the design's hint.
                child: EmptyState(
                  id: '$_id.empty',
                  icon: Symbols.shield_person_rounded,
                  title: "You haven't blocked anyone.",
                  text:
                      'If someone bothers you, you can block them from their cinema or from a '
                      'message.',
                  card: false,
                ),
              ),
            ),
          ),
        ],
      );
    }
    final count = _users.length;
    return ListView.builder(
      itemCount: count + 2,
      itemBuilder: (context, index) {
        if (index == 0) return _intro();
        if (index == count + 1) return _footer();
        return Padding(
          padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
          child: _row(
            _users[index - 1],
            first: index == 1,
            last: index == count,
          ),
        );
      },
    );
  }

  /// Loads the next page once the end of the list is built.
  Widget _footer() {
    if (_failed) {
      return Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        child: ErrorState(
          id: '$_id.load-failed',
          inline: true,
          onRetry: _loadMore,
        ),
      );
    }
    if (!_more) return const SizedBox(height: SolarisSpacing.s8);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) unawaited(_loadMore());
    });
    return const Padding(
      padding: EdgeInsets.all(SolarisSpacing.s4),
      child: Center(child: CircularProgressIndicator()),
    );
  }

  Widget _row(BlockedUser user, {required bool first, required bool last}) {
    final colors = context.colors;
    final type = context.type;
    // Keyed by user id: usernames such as `_abc` or `a__b` make no valid test id.
    final key = '$_id.row.${user.id}';
    const radius = Radius.circular(SolarisRadius.l);
    return withTestId(
      key,
      Container(
        decoration: BoxDecoration(
          color: colors.surface1,
          borderRadius: BorderRadius.vertical(
            top: first ? radius : Radius.zero,
            bottom: last ? radius : Radius.zero,
          ),
          border: first
              ? null
              : Border(top: BorderSide(color: colors.outlineSubtle)),
        ),
        padding: const EdgeInsets.symmetric(
          horizontal: SolarisSpacing.s4,
          vertical: SolarisSpacing.s3,
        ),
        child: Row(
          children: [
            Avatar(name: user.username),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    '@${user.username}',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: type.titleM,
                  ),
                  Text(
                    'Blocked ${formatDay(user.blockedAt)}',
                    style: type.bodyM.copyWith(color: colors.textSecondary),
                  ),
                ],
              ),
            ),
            const SizedBox(width: SolarisSpacing.s2),
            Button.secondary(
              id: '$key.unblock',
              label: 'Unblock',
              semanticLabel: 'Unblock @${user.username}',
              onPressed: _unblocking.contains(user.id)
                  ? null
                  : () => _unblock(user),
            ),
          ],
        ),
      ),
    );
  }
}
