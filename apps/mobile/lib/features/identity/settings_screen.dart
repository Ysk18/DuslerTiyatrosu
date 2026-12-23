import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';
import 'privacy_rules.dart';

const _id = ScreenIds.settings;

/// M-SETTINGS-01 Settings hub (FR-01.11), opened from the Profile tab's settings icon: ACCOUNT
/// (Account, Verified account, Region), PRIVACY AND SAFETY (Privacy, Blocked users) and the Log
/// out card ("Log out?"). The rows show their current value when it could be read.
///
/// The design's ABOUT group (About Solaris, Community rules, Terms and privacy policy) is left
/// out: none of those pages exists yet, in the app or on the web.
class SettingsScreen extends StatefulWidget {
  const SettingsScreen({super.key});

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  bool _loaded = false;

  /// The profile level for the Privacy row ("Profile: Public"); none until read.
  PrivacyLevel? _profile;

  /// The latest verification answer for the Verified account row; none until read.
  MyVerification? _verification;

  /// How many users are blocked ("3 people"), `null` until read; [_moreBlocked] past one page.
  int? _blocked;
  bool _moreBlocked = false;

  /// The server's country names (BG-ID-07) for the Region row; the first eight until read.
  List<(String, String)> _countries = countries;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_loaded) {
      _loaded = true;
      // The Region row shows the account's country; read the account once if this app run has
      // not.
      if (AppScope.of(context).session.me == null) unawaited(loadMe(context));
      unawaited(_loadValues());
    }
  }

  /// Reads the rows' values again, also after coming back from a row's screen. A row works
  /// without its value.
  Future<void> _loadValues() async {
    final api = AppScope.of(context).api;
    await Future.wait([
      () async {
        final list = await loadCountries(context);
        if (list != null && mounted) setState(() => _countries = list);
      }(),
      () async {
        try {
          final settings = await api.users.privacy();
          if (mounted) setState(() => _profile = settings.profile);
        } on DioException {
          // No value.
        }
      }(),
      () async {
        try {
          final answer = await api.verification.myStatus();
          if (mounted) setState(() => _verification = answer);
        } on Object {
          // No value.
        }
      }(),
      () async {
        try {
          final page = await api.users.blockedUsers(page: 1);
          if (mounted) {
            setState(() {
              _blocked = page.items.length;
              _moreBlocked = page.hasMore;
            });
          }
        } on DioException {
          // No value.
        }
      }(),
    ]);
  }

  Future<void> _open(String path) async {
    await context.push(path);
    if (mounted) unawaited(_loadValues());
  }

  Future<void> _logOut() async {
    final confirmed = await confirmSheet(
      context,
      sheetId: '$_id.log-out-confirmation',
      confirmId: '$_id.log-out-confirm',
      cancelId: '$_id.log-out-cancel',
      title: 'Log out?',
      confirmLabel: 'Log out',
    );
    if (!confirmed || !mounted) return;
    await AppScope.of(context).session.logOut();
  }

  String? get _blockedValue => switch (_blocked) {
    null || 0 => null,
    final count when _moreBlocked => '$count+ people',
    1 => '1 person',
    final count => '$count people',
  };

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final session = AppScope.of(context).session;
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: 'Settings',
        leading: AppBarLeading.back,
        // Settings can be the only screen (a `go` from elsewhere): Back then opens Profile,
        // where Settings lives, instead of doing nothing (#453).
        onBack: () =>
            context.canPop() ? context.pop() : context.go(Paths.profile),
      ),
      body: ListenableBuilder(
        listenable: session,
        builder: (context, _) {
          final me = session.me;
          final verification = _verification;
          return Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              const SectionLabel('ACCOUNT'),
              SettingsGroup(
                children: [
                  SettingsRow(
                    id: '$_id.account',
                    icon: Symbols.manage_accounts_rounded,
                    label: 'Account',
                    value: 'E-mail, username, password',
                    trailing: const Chevron(),
                    onTap: () => _open(Paths.account),
                  ),
                  SettingsRow(
                    id: '$_id.verified-account',
                    icon: Symbols.verified_user_rounded,
                    label: 'Verified account',
                    value: verification == null
                        ? null
                        : verifiedValue(verification.application),
                    trailing: const Chevron(),
                    onTap: () => _open(Paths.verified),
                  ),
                  SettingsRow(
                    id: '$_id.region',
                    icon: Symbols.public_rounded,
                    label: 'Region',
                    value: me == null
                        ? null
                        : countryName(me.country, _countries),
                    trailing: const Chevron(),
                    onTap: () => _open(Paths.region),
                  ),
                ],
              ),
              const SectionLabel('PRIVACY AND SAFETY'),
              SettingsGroup(
                children: [
                  SettingsRow(
                    id: '$_id.privacy',
                    icon: Symbols.lock_rounded,
                    label: 'Privacy',
                    value: switch (_profile) {
                      final level? => 'Profile: ${levelLabel(level)}',
                      null => null,
                    },
                    trailing: const Chevron(),
                    onTap: () => _open(Paths.privacy),
                  ),
                  SettingsRow(
                    id: '$_id.blocked-users',
                    icon: Symbols.block_rounded,
                    label: 'Blocked users',
                    value: _blockedValue,
                    trailing: const Chevron(),
                    onTap: () => _open(Paths.blockedUsers),
                  ),
                ],
              ),
              const SizedBox(height: SolarisSpacing.s8),
              SettingsGroup(
                children: [
                  withTestId(
                    '$_id.log-out',
                    Material(
                      type: MaterialType.transparency,
                      child: InkWell(
                        onTap: _logOut,
                        child: Padding(
                          padding: const EdgeInsets.all(SolarisSpacing.s5),
                          child: Row(
                            children: [
                              Icon(
                                Symbols.logout_rounded,
                                color: colors.dangerText,
                              ),
                              const SizedBox(width: SolarisSpacing.s4),
                              Text(
                                'Log out',
                                style: type.titleM.copyWith(
                                  color: colors.dangerText,
                                ),
                              ),
                            ],
                          ),
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ],
          );
        },
      ),
    );
  }
}

/// The Verified account row's value for the latest application (design M-VERIFIED-01, five
/// states).
String verifiedValue(MyApplication? application) => switch (application) {
  // The row shows the state, like the other rows show their value (M-SETTINGS-01, RR-080).
  null => 'Not verified',
  MyApplication(status: VerificationStatus.pending, :final createdAt) =>
    'Sent ${formatDay(createdAt)}',
  MyApplication(
    status: VerificationStatus.approved,
    :final accountType,
    :final decidedAt,
  ) =>
    decidedAt == null
        ? _accountTypeLabel(accountType)
        : '${_accountTypeLabel(accountType)} · since ${formatDay(decidedAt)}',
  MyApplication(
    status: VerificationStatus.rejected || VerificationStatus.revoked,
  ) =>
    'You can apply again',
};

String _accountTypeLabel(AccountType type) => switch (type) {
  AccountType.filmClub => 'Film club',
  AccountType.independentCinema => 'Independent cinema',
  AccountType.festival => 'Festival',
  AccountType.critic => 'Critic',
};
