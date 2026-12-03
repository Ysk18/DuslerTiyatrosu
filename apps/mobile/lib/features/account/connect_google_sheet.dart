import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/auth/models/google_link_request.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/google_auth.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../auth/auth_parts.dart';
import '../auth/google_parts.dart';

const _id = ScreenIds.account;

/// "Connect Google" on M-ACCOUNT-01: the account's password, then Google. The password keeps a
/// stolen session from adding a way in (identity spec §27, SEC-ID-21). Pops `true` once the API
/// linked the Google account.
class ConnectGoogleSheet extends StatefulWidget {
  const ConnectGoogleSheet({super.key});

  @override
  State<ConnectGoogleSheet> createState() => _ConnectGoogleSheetState();
}

class _ConnectGoogleSheetState extends State<ConnectGoogleSheet> {
  final _password = TextEditingController();
  bool _busy = false;
  String? _passwordError;
  String? _error;

  @override
  void dispose() {
    _password.dispose();
    super.dispose();
  }

  Future<void> _connect() async {
    if (_busy) return;
    if (_password.text.isEmpty) {
      setState(() {
        _passwordError = 'Enter your password first.';
        _error = null;
      });
      return;
    }
    final scope = AppScope.of(context);
    setState(() {
      _busy = true;
      _passwordError = null;
      _error = null;
    });
    String? passwordError;
    String? error;
    try {
      final token = await scope.google.idToken();
      await scope.api.auth.linkGoogle(
        body: GoogleLinkRequest(idToken: token, password: _password.text),
      );
      if (mounted) Navigator.of(context).pop(true);
      return;
    } on GoogleSignInFailed catch (failure) {
      error = failure.reason == GoogleFailure.cancelled
          ? 'Google sign-in was cancelled.'
          : "Couldn't connect Google. Try again.";
    } on DioException catch (failure) {
      final problem = ApiError.from(failure);
      if (problem.code == 'forbidden') {
        passwordError = 'Your password is incorrect.';
      } else {
        error = switch (problem) {
          ApiError(status: 409) =>
            'That Google account is connected to another Solaris account.',
          ApiError(code: 'validation') => "Couldn't connect Google. Try again.",
          ApiError(status: 404) => "Google sign-in isn't available right now.",
          ApiError(code: 'rate_limited') =>
            'Too many attempts. Try again later.',
          _ => problem.message,
        };
      }
    } on Object {
      error = "Couldn't connect Google. Try again.";
    }
    if (!mounted) return;
    setState(() {
      _busy = false;
      _passwordError = passwordError;
      _error = error;
    });
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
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
                Text('Connect Google', style: text.titleLarge),
                const SizedBox(height: SolarisSpacing.s2),
                Text(
                  'Enter your password, then choose the Google account to '
                  'connect.',
                  style: text.bodyMedium?.copyWith(
                    color: palette.textSecondary,
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s4),
                AuthField(
                  id: '$_id.connect-google-password',
                  controller: _password,
                  label: 'Password',
                  obscure: true,
                  error: _passwordError,
                  readOnly: _busy,
                  autocorrect: false,
                  autofillHints: const [AutofillHints.password],
                  textInputAction: TextInputAction.done,
                  onSubmitted: (_) => _connect(),
                ),
                const SizedBox(height: SolarisSpacing.s4),
                GoogleButton(
                  id: '$_id.connect-google-confirm',
                  busy: _busy,
                  onPressed: _connect,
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
                const SizedBox(height: SolarisSpacing.s2),
                TestId(
                  '$_id.connect-google-cancel',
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
