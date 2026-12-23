import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/google_auth.dart';
import '../../core/session/session_controller.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'delete_account_sheet.dart';
import 'parts.dart';

const _id = ScreenIds.account;

/// M-ACCOUNT-01 Account & security (FR-01.11, FR-01.15, FR-01.19): SIGN-IN (the e-mail, which
/// the app cannot change; the username; the password, or "Set a password" for a Google-only
/// account), CONNECTED ACCOUNTS (Google, when linked or when this phone can link one), SESSIONS
/// (log out here, log out of all devices) and deleting the account.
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
      unawaited(_load());
    }
  }

  /// Always reads the account afresh: the role or the password may have changed elsewhere.
  Future<void> _load() async {
    setState(() => _failed = false);
    final me = await loadMe(context);
    if (mounted && me == null) setState(() => _failed = true);
  }

  Future<void> _changeUsername() async {
    final changed = await context.push<bool>(Paths.changeUsername);
    if (changed == true && mounted) {
      showToast(
        context,
        'Username saved.',
        id: '${ScreenIds.changeUsername}.saved',
      );
    }
  }

  Future<void> _changePassword() async {
    final changed = await context.push<bool>(Paths.changePassword);
    if (changed == true && mounted) {
      // M-ACCOUNT-03.password-changed.
      showToast(
        context,
        'Password changed. Other devices were logged out.',
        id: '${ScreenIds.changePassword}.password-changed',
      );
    }
  }

  /// Connects Google in one step: Google's picker, then the link. No password (ADR 0027): the
  /// API e-mails the account a notice (E-05) instead. Then reads the account again.
  Future<void> _connectGoogle() async {
    if (_googleBusy) return;
    final scope = AppScope.of(context);
    setState(() => _googleBusy = true);
    String message;
    var kind = ToastKind.error;
    try {
      final token = await scope.google.idToken();
      await scope.api.auth.linkGoogle(body: GoogleLinkRequest(idToken: token));
      await _reloadMe(scope);
      message = 'Google connected.';
      kind = ToastKind.success;
    } on GoogleSignInFailed catch (failure) {
      if (failure.reason == GoogleFailure.cancelled) {
        message = 'Google sign-in was cancelled.';
        kind = ToastKind.info;
      } else {
        message = "Couldn't connect Google. Try again.";
      }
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
    showToast(context, message, kind: kind);
  }

  /// Disconnects Google (`409` means the account has no password), then reads the account again.
  Future<void> _disconnectGoogle() async {
    if (_googleBusy) return;
    final scope = AppScope.of(context);
    setState(() => _googleBusy = true);
    String message;
    var kind = ToastKind.error;
    try {
      await scope.api.auth.unlinkGoogle();
      await _reloadMe(scope);
      message = 'Google disconnected. Other devices were logged out.';
      kind = ToastKind.success;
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
    showToast(context, message, kind: kind);
  }

  static Future<void> _reloadMe(AppScope scope) async {
    try {
      scope.session.updateMe(await scope.api.auth.me());
    } on DioException {
      // The change is made; the screen shows it after the next load.
    }
  }

  /// How the user logs back in after logging out everywhere (design/copy.md).
  static String _again(Me me) => !me.hasPassword
      ? 'Google'
      : me.googleLinked
      ? 'your password or Google'
      : 'your password';

  Future<void> _logOutEverywhere(Me me) async {
    final confirmed = await confirmSheet(
      context,
      // The design's state id for this sheet (id-map.json).
      sheetId: '$_id.log-out-of-all-devices',
      confirmId: '$_id.log-out-everywhere-confirm',
      cancelId: '$_id.log-out-everywhere-cancel',
      title: 'Log out of all devices?',
      text:
          "You'll be logged out everywhere, including this phone. Log back in with "
          '${_again(me)}.',
      confirmLabel: 'Log out everywhere',
    );
    if (!confirmed || !mounted) return;
    final scope = AppScope.of(context);
    try {
      await scope.session.endWith(
        SessionEnd.loggedOutEverywhere,
        scope.api.auth.logoutAll,
      );
    } on DioException catch (error) {
      if (!mounted) return;
      showToast(context, ApiError.from(error).message, kind: ToastKind.error);
    }
  }

  /// The sheet deletes the account and ends the session itself.
  Future<void> _delete(Me me) => showSolarisSheet<bool>(
    context: context,
    enableDrag: false,
    builder: (context) => DeleteAccountSheet(hasPassword: me.hasPassword),
  );

  @override
  Widget build(BuildContext context) {
    final session = AppScope.of(context).session;
    return ListenableBuilder(
      listenable: session,
      builder: (context, _) {
        final me = session.me;
        return SolarisScaffold(
          id: _id,
          appBar: SolarisAppBar(
            id: _id,
            title: 'Account & security',
            leading: AppBarLeading.back,
            onBack: () => leaveTo(context, Paths.settings),
          ),
          scrollable: me != null,
          body: me != null
              ? _rows(me, session)
              : _failed
              ? ErrorState(id: '$_id.load-failed', onRetry: _load)
              : const Center(child: CircularProgressIndicator()),
        );
      },
    );
  }

  Widget _rows(Me me, SessionController session) {
    final colors = context.colors;
    final admin = me.role == UserRole.admin;
    final googleHere = AppScope.of(context).google.available;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        const SectionLabel('SIGN-IN'),
        SettingsGroup(
          children: [
            SettingsRow(
              id: '$_id.email',
              icon: Symbols.mail_rounded,
              label: 'E-mail',
              value: me.email,
              enabled: true,
              helper: "Your e-mail can't be changed in the app.",
              badge: Pill(
                text: 'Verified',
                icon: Symbols.check_rounded,
                background: colors.successContainer,
                foreground: colors.successText,
              ),
              trailing: Icon(
                Symbols.lock_rounded,
                size: 20,
                color: colors.textSecondary,
              ),
            ),
            SettingsRow(
              id: '$_id.username',
              icon: Symbols.alternate_email_rounded,
              label: 'Username',
              value: '@${me.username}',
              trailing: const Chevron(),
              onTap: () => unawaited(_changeUsername()),
            ),
            if (me.hasPassword)
              SettingsRow(
                id: '$_id.password',
                icon: Symbols.password_rounded,
                label: 'Password',
                value: 'Change password',
                trailing: const Chevron(),
                onTap: _changePassword,
              )
            else
              SettingsRow(
                id: '$_id.password',
                icon: Symbols.password_rounded,
                label: 'Password',
                value: 'Not set · Set a password',
                warnValue: true,
                trailing: const Chevron(),
                onTap: () => unawaited(context.push(Paths.setPassword)),
              ),
          ],
        ),
        if (me.googleLinked || googleHere) ...[
          const SectionLabel('CONNECTED ACCOUNTS'),
          SettingsGroup(
            children: [
              SettingsRow(
                id: '$_id.google',
                icon: Symbols.link_rounded,
                leading: const GoogleLogo(size: 24),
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
                    ? Button.secondary(
                        id: '$_id.disconnect-google',
                        label: 'Disconnect',
                        loading: _googleBusy,
                        onPressed: me.hasPassword ? _disconnectGoogle : null,
                      )
                    : Button.secondary(
                        id: '$_id.connect-google',
                        label: 'Connect',
                        loading: _googleBusy,
                        onPressed: _connectGoogle,
                      ),
              ),
            ],
          ),
        ],
        const SectionLabel('SESSIONS'),
        SettingsGroup(
          children: [
            SettingsRow(
              id: '$_id.log-out',
              icon: Symbols.logout_rounded,
              label: 'Log out',
              onTap: session.logOut,
            ),
            SettingsRow(
              id: '$_id.log-out-everywhere',
              icon: Symbols.devices_rounded,
              label: 'Log out of all devices',
              value: 'Including this phone',
              danger: true,
              onTap: () => _logOutEverywhere(me),
            ),
          ],
        ),
        const SizedBox(height: SolarisSpacing.s6),
        SettingsGroup(
          children: [
            SettingsRow(
              id: '$_id.delete-account',
              icon: Symbols.delete_forever_rounded,
              label: 'Delete account',
              danger: !admin,
              helper: admin
                  ? "You're an Admin. Another Admin has to remove your Admin role first."
                  : null,
              onTap: admin ? null : () => _delete(me),
            ),
          ],
        ),
      ],
    );
  }
}
