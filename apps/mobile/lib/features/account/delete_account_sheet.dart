import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/auth/models/delete_account_request.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/google_auth.dart';
import '../../core/session/session_controller.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../auth/auth_parts.dart';
import '../auth/google_parts.dart';

const _id = ScreenIds.account;

/// "Delete your account?" on M-ACCOUNT-01 (FR-01.19, UC-01.6; identity spec §6.1). Deleting is
/// immediate and cannot be undone. An account with a password confirms with it; one without
/// (Google-only) signs in with Google again (a fresh ID token of its own Google account). Pops
/// `true` once the API deleted the account.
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

  /// The Google ID token that confirms, for an account without a password.
  String? _googleToken;
  bool _googleBusy = false;

  @override
  void dispose() {
    _confirmation.dispose();
    super.dispose();
  }

  Future<void> _confirmWithGoogle() async {
    if (_googleBusy || _busy) return;
    final google = AppScope.of(context).google;
    setState(() {
      _googleBusy = true;
      _error = null;
    });
    String? token;
    try {
      token = await google.idToken();
    } on GoogleSignInFailed catch (failure) {
      if (failure.reason == GoogleFailure.failed) {
        _error = "Couldn't confirm with Google. Try again.";
      }
    }
    if (!mounted) return;
    setState(() {
      _googleBusy = false;
      _googleToken = token;
    });
  }

  Future<void> _delete() async {
    final confirmed = widget.hasPassword
        ? _confirmation.text.isNotEmpty
        : _googleToken != null;
    if (_busy || !confirmed) return;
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
            : DeleteAccountRequest(googleIdToken: _googleToken),
      );
      // The account is gone: end the session here, even if the sheet was closed meanwhile.
      if (mounted) Navigator.of(context).pop(true);
      await scope.session.end(SessionEnd.deleted);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        // A Google confirmation is used up: the user confirms again.
        _googleToken = null;
        _error = switch (failure) {
          ApiError(code: 'validation') when widget.hasPassword =>
            'Your password is incorrect. Nothing was deleted.',
          ApiError(code: 'validation') =>
            "Couldn't confirm with Google. Use the Google account connected "
                'to Solaris. Nothing was deleted.',
          ApiError(code: 'rate_limited') =>
            'Too many attempts. Try again in '
                '${_minutes(failure.retryAfter)} minutes.',
          ApiError(code: 'conflict') => "You're an Admin. Another Admin has to remove your Admin role first.",
          _ => sentence(failure.message),
        };
      });
    }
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
    final google = AppScope.of(context).google;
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
                if (widget.hasPassword) ...[
                  Text(
                    'Enter your password to confirm.',
                    style: text.bodyMedium,
                  ),
                  const SizedBox(height: SolarisSpacing.s2),
                  AuthField(
                    id: '$_id.delete-confirmation',
                    controller: _confirmation,
                    label: 'Password',
                    obscure: true,
                    error: _error,
                    readOnly: _busy,
                    autocorrect: false,
                    autofillHints: const [AutofillHints.password],
                    textInputAction: TextInputAction.done,
                    onSubmitted: (_) => _delete(),
                  ),
                ] else if (google.available) ...[
                  Text(
                    _googleToken == null
                        ? 'Sign in with Google again to confirm.'
                        : 'Confirmed with Google.',
                    style: text.bodyMedium,
                  ),
                  const SizedBox(height: SolarisSpacing.s2),
                  if (_googleToken == null)
                    GoogleButton(
                      id: '$_id.delete-google',
                      busy: _googleBusy,
                      onPressed: _busy ? null : _confirmWithGoogle,
                    ),
                  if (_error != null)
                    Padding(
                      padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                      child: Text(
                        _error!,
                        style: text.bodyMedium?.copyWith(
                          color: palette.dangerText,
                        ),
                      ),
                    ),
                  const SizedBox(height: SolarisSpacing.s4),
                ] else ...[
                  Text(
                    'Google sign-in is not available here. Set a password '
                    'first, then confirm with it.',
                    style: text.bodyMedium,
                  ),
                  const SizedBox(height: SolarisSpacing.s4),
                ],
                SubmitButton(
                  id: '$_id.delete-confirm',
                  label: 'Delete account',
                  destructive: true,
                  busy: _busy,
                  // Without a password, Delete waits for the Google confirmation.
                  onPressed: widget.hasPassword || _googleToken != null
                      ? _delete
                      : null,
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
