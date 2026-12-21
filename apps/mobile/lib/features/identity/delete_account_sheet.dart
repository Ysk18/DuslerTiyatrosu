import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/google_auth.dart';
import '../../core/session/session_controller.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';

const _id = ScreenIds.account;

/// "Delete your account?" on M-ACCOUNT-01 (FR-01.19, UC-01.6; identity spec §6.1; design
/// question 24). Deleting is immediate and cannot be undone. An account with a password confirms
/// with it; one without (Google-only) signs in with Google again (a fresh ID token of its own
/// Google account), never with its username. While the request runs the sheet cannot be closed;
/// once the API deleted the account the session ends, even if the sheet is gone.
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

  /// The Google ID token that confirms, for an account without a password. Never stored.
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
    String? error;
    try {
      token = await google.idToken();
    } on GoogleSignInFailed catch (failure) {
      if (failure.reason == GoogleFailure.failed) {
        error = "Couldn't confirm with Google. Try again.";
      }
    } on Object {
      error = "Couldn't confirm with Google. Try again.";
    }
    if (!mounted) return;
    setState(() {
      _googleBusy = false;
      _googleToken = token;
      _error = error;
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
    final scope = AppScope.of(context);
    final navigator = Navigator.of(context);
    try {
      // The account is gone: end the session here, even if the sheet was closed meanwhile.
      await scope.session.endWith(SessionEnd.deleted, () async {
        await scope.api.auth.deleteAccount(
          body: widget.hasPassword
              ? DeleteAccountRequest(password: _confirmation.text)
              : DeleteAccountRequest(googleIdToken: _googleToken),
        );
        if (mounted) navigator.pop(true);
      });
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
                '${waitInWords(failure.retryAfter)}.',
          ApiError(code: 'conflict') => "You're an Admin. Another Admin has to remove your Admin role first.",
          _ => sentence(failure.message),
        };
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final google = AppScope.of(context).google;
    final error = _error;
    final Widget confirm;
    if (widget.hasPassword) {
      confirm = SolarisTextField(
        id: '$_id.delete-confirmation',
        kind: TextFieldKind.password,
        controller: _confirmation,
        label: 'Password',
        errorText: error,
        readOnly: _busy,
        autofillHints: _busy ? null : const [AutofillHints.password],
        textInputAction: TextInputAction.done,
        onSubmitted: (_) => _delete(),
      );
    } else if (google.available) {
      confirm = Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (_googleToken == null)
            GoogleButton(
              id: '$_id.delete-google',
              busy: _googleBusy,
              onPressed: _busy ? null : _confirmWithGoogle,
            ),
          if (error != null)
            Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s2),
              child: Text(
                error,
                style: type.bodyM.copyWith(color: colors.dangerText),
              ),
            ),
        ],
      );
    } else {
      confirm = const SizedBox.shrink();
    }
    final instruction = widget.hasPassword
        ? 'Enter your password to confirm.'
        : !google.available
        ? 'Google sign-in is not available here. Set a password first, then '
              'confirm with it.'
        : _googleToken == null
        ? 'Sign in with Google again to confirm.'
        : 'Confirmed with Google.';
    // While deleting, the system back and the barrier do not close the sheet.
    return PopScope(
      canPop: !_busy,
      child: SolarisBottomSheet(
        title: 'Delete your account?',
        text:
            'Your cinema, diary, ratings, reviews, lists, matches and messages are deleted '
            "now. This can't be undone. Rooms you own pass to another member.",
        content: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              instruction,
              style: type.bodyM.copyWith(color: colors.textPrimary),
            ),
            const SizedBox(height: SolarisSpacing.s3),
            confirm,
          ],
        ),
        actions: [
          Button(
            id: '$_id.delete-confirm',
            label: 'Delete account',
            variant: ButtonVariant.destructiveConfirm,
            loading: _busy,
            loadingLabel: 'Deleting',
            expand: true,
            // Without a password, Delete waits for the Google confirmation.
            onPressed: widget.hasPassword || _googleToken != null
                ? _delete
                : null,
          ),
          Button.secondary(
            id: '$_id.delete-cancel',
            label: 'Cancel',
            expand: true,
            onPressed: _busy ? null : () => Navigator.of(context).pop(false),
          ),
        ],
      ),
    );
  }
}
