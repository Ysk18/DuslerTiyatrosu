import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../account/account_parts.dart';
import 'verification_parts.dart';

/// The row's test id: inside Account and security (M-ACCOUNT-01).
const verifiedEntryId = '${ScreenIds.account}.verified-account';

/// M-VERIFIED-01: the Verified account row of Account and security, with the state at a glance.
/// Opens the verified account screen and reads the state again on the way back. While the state
/// is loading, or if it could not be read, the row still opens the screen, without a value.
class VerifiedEntryRow extends StatefulWidget {
  const VerifiedEntryRow({super.key});

  @override
  State<VerifiedEntryRow> createState() => _VerifiedEntryRowState();
}

class _VerifiedEntryRowState extends State<VerifiedEntryRow> {
  MyVerification? _answer;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      _load();
    }
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    try {
      final answer = await api.verification.myStatus();
      if (mounted) setState(() => _answer = answer);
    } on Object {
      // No value on the row; the screen itself says what went wrong.
    }
  }

  Future<void> _open() async {
    await context.push(Routes.verified);
    if (mounted) await _load();
  }

  @override
  Widget build(BuildContext context) {
    final answer = _answer;
    return SettingsRow(
      id: verifiedEntryId,
      icon: Icons.verified_user_outlined,
      label: 'Verified account',
      value: answer == null ? null : entryValue(answer.application),
      trailing: chevron,
      onTap: _open,
    );
  }
}

/// The row's value for the latest application (design M-VERIFIED-01, five states).
String entryValue(MyApplication? app) => switch (app?.status) {
  null => 'For film clubs, cinemas, festivals and critics',
  VerificationStatus.pending => 'Sent ${shortDate(app!.createdAt)}',
  VerificationStatus.approved =>
    app!.decidedAt == null
        ? accountTypeLabel(app.accountType)
        : '${accountTypeLabel(app.accountType)} · since ${shortDate(app.decidedAt!)}',
  VerificationStatus.rejected ||
  VerificationStatus.revoked => 'You can apply again',
};
