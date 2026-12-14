import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/auth/models/google_link_request.dart';
import '../../api/generated/auth/models/me.dart';
import '../../api/generated/admin/models/user_role.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/google_auth.dart';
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
/// password), the connected Google account (when linked, or when this phone can link one),
/// sessions (log out here, log out of all devices) and deleting the account.
class AccountScreen extends StatefulWidget {
  const AccountScreen({super.key});

  @override
  State<AccountScreen> createState() => _AccountScreenState();
}

class _AccountScreenState extends State<AccountScreen> {
  bool _started = false;
  bool _failed = false;
  bool _googleBusy = false;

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

  /// Connects Google in one step: Google's picker, then the link. No password (ADR 0027): the
  /// API e-mails the account a notice (E-05) instead. Then reads the account again.
  Future<void> _connectGoogle() async {
    if (_googleBusy) return;
    final scope = AppScope.of(context);
    final messenger = ScaffoldMessenger.of(context);
    setState(() => _googleBusy = true);
    String message;
    try {
      final token = await scope.google.idToken();
      await scope.api.auth.linkGoogle(body: GoogleLinkRequest(idToken: token));
      await _reloadMe(scope);
      message = 'Google connected.';
    } on GoogleSignInFailed catch (failure) {
      message = failure.reason == GoogleFailure.cancelled
          ? 'Google sign-in was cancelled.'
          : "Couldn't connect Google. Try again.";
    } on DioException catch (error) {
      message = switch (ApiError.from(error)) {
        ApiError(status: 409) =>
          'That Google account is connected to another Solaris account.',
        ApiError(code: 'validation') => "Couldn't connect Google. Try again.",
        ApiError(status: 404) => "Google sign-in isn't available right now.",
        ApiError(code: 'rate_limited') => 'Too many attempts. Try again later.',
        final failure => failure.message,
      };
    } on Object {
      // Any other failure of the Google plugin: the button must work again.
      message = "Couldn't connect Google. Try again.";
    }
    if (!mounted) return;
    setState(() => _googleBusy = false);
    messenger.showSnackBar(SnackBar(content: Text(message)));
  }

  /// Disconnects Google (`409` means the account has no password), then reads the account again.
  Future<void> _disconnectGoogle() async {
    if (_googleBusy) return;
    final scope = AppScope.of(context);
    final messenger = ScaffoldMessenger.of(context);
    setState(() => _googleBusy = true);
    String message;
    try {
      await scope.api.auth.unlinkGoogle();
      await _reloadMe(scope);
      message = 'Google disconnected.';
    } on DioException catch (error) {
      message = switch (ApiError.from(error)) {
        ApiError(status: 409) =>
          'Set a password first, so you can still log in after disconnecting '
              'Google.',
        ApiError(code: 'rate_limited') => 'Too many attempts. Try again later.',
        final failure => failure.message,
      };
    }
    if (!mounted) return;
    setState(() => _googleBusy = false);
    messenger.showSnackBar(SnackBar(content: Text(message)));
  }

  static Future<void> _reloadMe(AppScope scope) async {
    try {
      scope.session.updateMe(await scope.api.auth.me());
    } on DioException {
      // The change is made; the screen shows it after the next load.
    }
  }

  Future<void> _logOutEverywhere(Me me) async {
    final confirmed = await showModalBottomSheet<bool>(
      context: context,
      builder: (context) => _LogOutEverywhereSheet(me: me),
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
    final googleHere = AppScope.of(context).google.available;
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
        if (me.googleLinked || googleHere) ...[
          const SettingsSection('CONNECTED ACCOUNTS'),
          SettingsRow(
            id: '$_id.google',
            icon: Icons.link,
            label: 'Google',
            enabled: true,
            value: me.googleLinked
                ? 'Connected · ${me.googleEmail ?? ''}'
                : 'Not connected',
            helper: me.googleLinked && !me.hasPassword
                ? 'Set a password first, so you can still log in after '
                      'disconnecting Google.'
                : null,
            trailing: me.googleLinked
                ? TestId(
                    '$_id.disconnect-google',
                    child: TextButton(
                      onPressed: me.hasPassword && !_googleBusy
                          ? _disconnectGoogle
                          : null,
                      child: const Text('Disconnect'),
                    ),
                  )
                : TestId(
                    '$_id.connect-google',
                    child: TextButton(
                      onPressed: _googleBusy ? null : _connectGoogle,
                      child: const Text('Connect'),
                    ),
                  ),
          ),
        ],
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
          onTap: () => _logOutEverywhere(me),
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
  const _LogOutEverywhereSheet({required this.me});

  final Me me;

  /// How the user logs back in (design/copy.md).
  String get _again => !me.hasPassword
      ? 'Google'
      : me.googleLinked
      ? 'your password or Google'
      : 'your password';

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
                "You'll be logged out everywhere, including this phone. Log back "
                'in with $_again.',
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
