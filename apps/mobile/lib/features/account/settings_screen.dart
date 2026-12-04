import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import 'account_parts.dart';

const _id = ScreenIds.settings;

/// M-SETTINGS-01 Settings hub (FR-01.11), opened from the Profile tab's settings icon. This first
/// version has the rows identity owns: Account, Region and Log out (with "Log out?"). Verified
/// account, Privacy, Blocked users and About are added by their owners.
class SettingsScreen extends StatefulWidget {
  const SettingsScreen({super.key});

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  bool _loaded = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    // The Region row shows the account's country; read the account once if this app run has not.
    if (!_loaded) {
      _loaded = true;
      if (AppScope.of(context).session.me == null) loadMe(context);
    }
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
