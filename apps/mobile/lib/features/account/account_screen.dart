import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/auth/models/me.dart';
import '../../api/generated/admin/models/user_role.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/session_controller.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../catalog/parts.dart' show LoadFailed;
import '../verification/verified_entry_row.dart';
import 'account_parts.dart';
import 'delete_account_sheet.dart';

const _id = ScreenIds.account;

/// M-ACCOUNT-01 Account and security (FR-01.11, FR-01.15, FR-01.19). Sign-in (e-mail, username,
/// password), sessions (log out here, log out of all devices) and deleting the account. Google
/// sign-in is hidden for now, so there is no "Connected accounts" section.
class AccountScreen extends StatefulWidget {
  const AccountScreen({super.key});

  @override
  State<AccountScreen> createState() => _AccountScreenState();
}

class _AccountScreenState extends State<AccountScreen> {
  bool _started = false;
  bool _failed = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      _load();
    }
  }

  /// Always reads the account afresh: the role or the password may have changed elsewhere.
  Future<void> _load() async {
    setState(() => _failed = false);
    final me = await loadMe(context);
    if (mounted && me == null) setState(() => _failed = true);
  }

  Future<void> _changePassword() async {
    final changed = await context.push<bool>(Routes.changePassword);
    if (changed == true && mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Password changed. Other devices were logged out.'),
        ),
      );
    }
  }

  Future<void> _logOutEverywhere() async {
    final confirmed = await showModalBottomSheet<bool>(
      context: context,
      builder: (context) => const _LogOutEverywhereSheet(),
    );
    if (confirmed != true || !mounted) return;
    final scope = AppScope.of(context);
    try {
      await scope.api.auth.logoutAll();
      await scope.session.end(SessionEnd.loggedOutEverywhere);
    } on DioException catch (error) {
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(ApiError.from(error).message)));
    }
  }

  /// The sheet deletes the account and ends the session itself.
  Future<void> _delete(Me me) => showModalBottomSheet<bool>(
    context: context,
    isScrollControlled: true,
    builder: (context) => DeleteAccountSheet(hasPassword: me.hasPassword),
  );

  @override
  Widget build(BuildContext context) {
    final session = AppScope.of(context).session;
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(title: const Text('Account & security')),
        body: ListenableBuilder(
          listenable: session,
          builder: (context, _) {
            final me = session.me;
            if (me != null) return _rows(me, session);
            if (_failed) return LoadFailed(screenId: _id, retry: _load);
            return const Center(child: CircularProgressIndicator());
          },
        ),
      ),
    );
  }

  Widget _rows(Me me, SessionController session) {
    final admin = me.role == UserRole.admin;
    return ListView(
      children: [
        const SettingsSection('SIGN-IN'),
        SettingsRow(
          id: '$_id.email',
          icon: Icons.mail_outline,
          label: 'E-mail',
          value: me.email,
          helper: "Your e-mail can't be changed in the app.",
          trailing: const Icon(Icons.lock_outline),
        ),
        SettingsRow(
          id: '$_id.username',
          icon: Icons.alternate_email,
          label: 'Username',
          value: '@${me.username}',
          trailing: chevron,
          onTap: () => context.push(Routes.changeUsername),
        ),
        if (me.hasPassword)
          SettingsRow(
            id: '$_id.password',
            icon: Icons.password,
            label: 'Password',
            value: 'Change password',
            trailing: chevron,
            onTap: _changePassword,
          )
        else
          SettingsRow(
            id: '$_id.password',
            icon: Icons.password,
            label: 'Password',
            value: 'Not set · Set a password',
            warnValue: true,
            trailing: chevron,
            onTap: () => context.push(Routes.setPassword),
          ),
        const SettingsSection('VERIFICATION'),
        const VerifiedEntryRow(),
        const SettingsSection('SESSIONS'),
        SettingsRow(
          id: '$_id.log-out',
          icon: Icons.logout,
          label: 'Log out',
          onTap: session.logOut,
        ),
        SettingsRow(
          id: '$_id.log-out-everywhere',
          icon: Icons.devices,
          label: 'Log out of all devices',
          value: 'Including this phone',
          danger: true,
          onTap: _logOutEverywhere,
        ),
        const SettingsSection('DELETE ACCOUNT'),
        SettingsRow(
          id: '$_id.delete-account',
          icon: Icons.delete_forever_outlined,
          label: 'Delete account',
          danger: true,
          helper: admin
              ? "You're an Admin. Another Admin has to remove your Admin role first."
              : null,
          onTap: admin ? null : () => _delete(me),
        ),
        const SizedBox(height: SolarisSpacing.s8),
      ],
    );
  }
}

/// M-ACCOUNT-01.log-out-of-all-devices: the confirmation sheet.
class _LogOutEverywhereSheet extends StatelessWidget {
  const _LogOutEverywhereSheet();

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    // The design's state id for this sheet (id-map.json).
    return TestId(
      '$_id.log-out-of-all-devices',
      child: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(SolarisSpacing.s6),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text('Log out of all devices?', style: text.titleLarge),
              const SizedBox(height: SolarisSpacing.s2),
              Text(
                "You'll need to log in again everywhere, including here.",
                style: text.bodyMedium?.copyWith(color: palette.textSecondary),
              ),
              const SizedBox(height: SolarisSpacing.s6),
              TestId(
                '$_id.log-out-everywhere-confirm',
                child: OutlinedButton(
                  style: OutlinedButton.styleFrom(
                    foregroundColor: palette.dangerText,
                    side: BorderSide(color: palette.dangerText, width: 1.5),
                    backgroundColor: Colors.transparent,
                  ),
                  onPressed: () => Navigator.of(context).pop(true),
                  child: const Text('Log out everywhere'),
                ),
              ),
              const SizedBox(height: SolarisSpacing.s2),
              TestId(
                '$_id.log-out-everywhere-cancel',
                child: OutlinedButton(
                  onPressed: () => Navigator.of(context).pop(false),
                  child: const Text('Cancel'),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
