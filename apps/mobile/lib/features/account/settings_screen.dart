import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/users/models/privacy_level.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../privacy/privacy_rules.dart' show levelLabel;
import 'account_parts.dart';

const _id = ScreenIds.settings;

/// M-SETTINGS-01 Settings hub (FR-01.11), opened from the Profile tab's settings icon. This first
/// version has the rows identity owns: Account, Region, Privacy, Blocked users and Log out (with
/// "Log out?").
/// Verified account and About are added by their owners.
class SettingsScreen extends StatefulWidget {
  const SettingsScreen({super.key});

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  bool _loaded = false;

  /// The profile level for the Privacy row ("Profile: Public"); none until read.
  PrivacyLevel? _profile;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    // The Region row shows the account's country; read the account once if this app run has not.
    if (!_loaded) {
      _loaded = true;
      if (AppScope.of(context).session.me == null) loadMe(context);
      unawaited(_loadPrivacy());
    }
  }

  /// Reads the profile level again, also after coming back from Privacy.
  Future<void> _loadPrivacy() async {
    try {
      final settings = await AppScope.of(context).api.users.privacy();
      if (mounted) setState(() => _profile = settings.profile);
    } on DioException {
      // The row works without its value.
    }
  }

  Future<void> _open(String route) async {
    await context.push(route);
    if (mounted) unawaited(_loadPrivacy());
  }

  Future<void> _logOut() async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Log out?'),
        actions: [
          TestId(
            '$_id.log-out-cancel',
            child: TextButton(
              onPressed: () => Navigator.of(context).pop(false),
              child: const Text('Cancel'),
            ),
          ),
          TestId(
            '$_id.log-out-confirm',
            child: OutlinedButton(
              style: OutlinedButton.styleFrom(
                foregroundColor: context.palette.dangerText,
                side: BorderSide(color: context.palette.dangerText),
              ),
              onPressed: () => Navigator.of(context).pop(true),
              child: const Text('Log out'),
            ),
          ),
        ],
      ),
    );
    if (confirmed != true || !mounted) return;
    await AppScope.of(context).session.logOut();
  }

  @override
  Widget build(BuildContext context) {
    final session = AppScope.of(context).session;
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(title: const Text('Settings')),
        body: ListenableBuilder(
          listenable: session,
          builder: (context, _) {
            final me = session.me;
            return ListView(
              children: [
                const SettingsSection('ACCOUNT'),
                SettingsRow(
                  id: '$_id.account',
                  icon: Icons.manage_accounts_outlined,
                  label: 'Account',
                  value: 'E-mail, username, password',
                  trailing: chevron,
                  onTap: () => context.push(Routes.account),
                ),
                SettingsRow(
                  id: '$_id.region',
                  icon: Icons.public,
                  label: 'Region',
                  value: me == null ? null : countryName(me.country),
                  trailing: chevron,
                  onTap: () => context.push(Routes.region),
                ),
                const SettingsSection('PRIVACY AND SAFETY'),
                SettingsRow(
                  id: '$_id.privacy',
                  icon: Icons.lock_outline,
                  label: 'Privacy',
                  value: switch (_profile) {
                    final level? => 'Profile: ${levelLabel(level)}',
                    null => null,
                  },
                  trailing: chevron,
                  onTap: () => _open(Routes.privacy),
                ),
                SettingsRow(
                  id: '$_id.blocked-users',
                  icon: Icons.block,
                  label: 'Blocked users',
                  trailing: chevron,
                  onTap: () => context.push(Routes.blockedUsers),
                ),
                const Divider(),
                SettingsRow(
                  id: '$_id.log-out',
                  icon: Icons.logout,
                  label: 'Log out',
                  danger: true,
                  onTap: _logOut,
                ),
              ],
            );
          },
        ),
      ),
    );
  }
}
