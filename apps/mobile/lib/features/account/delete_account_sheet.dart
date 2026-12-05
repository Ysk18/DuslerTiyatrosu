import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/auth/models/delete_account_request.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/session_controller.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../auth/auth_parts.dart';

const _id = ScreenIds.account;

/// "Delete your account?" on M-ACCOUNT-01 (FR-01.19, UC-01.6; identity spec §6.1). Deleting is
/// immediate and cannot be undone. An account with a password confirms with it; one without
/// (Google-only) types its username. Pops `true` once the API deleted the account.
class DeleteAccountSheet extends StatefulWidget {
  const DeleteAccountSheet({super.key, required this.hasPassword});

  final bool hasPassword;

  @override
  State<DeleteAccountSheet> createState() => _DeleteAccountSheetState();
}

class _DeleteAccountSheetState extends State<DeleteAccountSheet> {
  final _confirmation = TextEditingController();
  bool _busy = false;
  String? _error;

  @override
  void dispose() {
    _confirmation.dispose();
    super.dispose();
  }

  Future<void> _delete() async {
    if (_busy || _confirmation.text.isEmpty) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    final value = _confirmation.text;
    final scope = AppScope.of(context);
    try {
      await scope.api.auth.deleteAccount(
        body: widget.hasPassword
            ? DeleteAccountRequest(password: value)
            : DeleteAccountRequest(username: _username(value)),
      );
      // The account is gone: end the session here, even if the sheet was closed meanwhile.
      if (mounted) Navigator.of(context).pop(true);
      await scope.session.end(SessionEnd.deleted);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        _error = switch (failure) {
          ApiError(code: 'validation') when widget.hasPassword =>
            'Your password is incorrect. Nothing was deleted.',
          ApiError(code: 'validation') =>
            "The username doesn't match. Nothing was deleted.",
          ApiError(code: 'rate_limited') =>
            'Too many attempts. Try again in '
                '${_minutes(failure.retryAfter)} minutes.',
          ApiError(code: 'conflict') => "You're an Admin. Another Admin has to remove your Admin role first.",
          _ => sentence(failure.message),
        };
      });
    }
  }

  /// The typed username without spaces or the `@` the field already shows.
  static String _username(String typed) {
    final name = typed.trim();
    return name.startsWith('@') ? name.substring(1) : name;
  }

  /// Whole minutes, rounded up, at least one.
  static int _minutes(Duration? wait) {
    final seconds = wait?.inSeconds ?? 60;
    return seconds <= 60 ? 1 : (seconds + 59) ~/ 60;
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    // While deleting, back and the barrier do not close the sheet.
    return PopScope(
      canPop: !_busy,
      child: Padding(
        padding: EdgeInsets.only(
          bottom: MediaQuery.viewInsetsOf(context).bottom,
        ),
        child: SafeArea(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(SolarisSpacing.s6),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Text('Delete your account?', style: text.titleLarge),
                const SizedBox(height: SolarisSpacing.s2),
                Text(
                  'Your cinema, diary, ratings, reviews, lists, matches and messages are deleted '
                  "now. This can't be undone. Rooms you own pass to another member.",
                  style: text.bodyMedium?.copyWith(
                    color: palette.textSecondary,
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s4),
                Text(
                  widget.hasPassword
                      ? 'Enter your password to confirm.'
                      : 'Type your username to confirm.',
                  style: text.bodyMedium,
                ),
                const SizedBox(height: SolarisSpacing.s2),
                AuthField(
                  id: '$_id.delete-confirmation',
                  controller: _confirmation,
                  label: widget.hasPassword ? 'Password' : 'Username',
                  prefix: widget.hasPassword ? null : '@',
                  obscure: widget.hasPassword,
                  error: _error,
                  readOnly: _busy,
                  autocorrect: false,
                  autofillHints: widget.hasPassword
                      ? const [AutofillHints.password]
                      : null,
                  textInputAction: TextInputAction.done,
                  onSubmitted: (_) => _delete(),
                ),
                SubmitButton(
                  id: '$_id.delete-confirm',
                  label: 'Delete account',
                  destructive: true,
                  busy: _busy,
                  onPressed: _delete,
                ),
                const SizedBox(height: SolarisSpacing.s2),
                TestId(
                  '$_id.delete-cancel',
                  child: OutlinedButton(
                    onPressed: _busy
                        ? null
                        : () => Navigator.of(context).pop(false),
                    child: const Text('Cancel'),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
