import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/api/auth_interceptor.dart';
import '../../design/design.dart';
import 'checks.dart';
import 'parts.dart';

const _id = ScreenIds.changePassword;

/// M-ACCOUNT-03 Change password (FR-01.13, FR-01.2): `POST /api/auth/password/change`. Every
/// other session ends, this one stays. Pops `true` on success, so M-ACCOUNT-01 shows
/// "Password changed. Other devices were logged out." (M-ACCOUNT-03.password-changed).
///
/// A wrong current password answers `401`. The request is sent once
/// ([AuthInterceptor.sendOnce]): a refresh and a second try would use two of the five attempts
/// (SEC-MOB-06), so an access token about to expire is refreshed before the call instead. The
/// `401` is shown here, and the user stays logged in. The strength meter under the new password
/// previews the server's verdict 300 ms after typing stops ("GOOD · 3/4"; BG-ID-02), with the
/// account's e-mail and username as hints; the button stays enabled and the change decides.
class ChangePasswordScreen extends StatefulWidget {
  const ChangePasswordScreen({super.key});

  @override
  State<ChangePasswordScreen> createState() => _ChangePasswordScreenState();
}

class _ChangePasswordScreenState extends State<ChangePasswordScreen> {
  final _current = TextEditingController();
  final _new = TextEditingController();
  bool _busy = false;
  DateTime? _retryAt;
  String? _currentError;
  String? _newError;
  bool _offline = false;

  /// A failure that belongs to no field.
  String? _formError;

  late final _strength = PasswordStrengthPreview(
    (body) => AppScope.of(context).api.auth.passwordStrength(body: body),
  );

  @override
  void initState() {
    super.initState();
    _strength.addListener(_previewed);
  }

  void _previewed() => setState(() {});

  @override
  void dispose() {
    _strength.dispose();
    _current.dispose();
    _new.dispose();
    super.dispose();
  }

  Future<void> _change() async {
    if (_busy) return;
    setState(() {
      _currentError = _current.text.isEmpty
          ? 'Enter your current password.'
          : null;
      _newError = newPasswordError(_new.text);
      _offline = false;
      _formError = null;
    });
    if (_currentError != null || _newError != null) return;
    setState(() => _busy = true);
    try {
      await AppScope.of(context).api.auth.changePassword(
        options: Options(extra: {AuthInterceptor.sendOnce: true}),
        body: ChangePasswordRequest(
          currentPassword: _current.text,
          newPassword: _new.text,
        ),
      );
      TextInput.finishAutofillContext();
      if (mounted) leaveTo(context, Paths.account, result: true);
    } on DioException catch (error) {
      if (!mounted) return;
      // The session ended before the call: the router shows Log in or the suspended screen.
      // Only the interceptor cancels here: this screen uses no `CancelToken`.
      if (error.type == DioExceptionType.cancel) {
        setState(() => _busy = false);
        return;
      }
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        switch (failure) {
          case ApiError(isNetwork: true):
            _offline = true;
          case ApiError(status: 401):
            _currentError = 'Your current password is incorrect.';
          case ApiError(code: 'rate_limited'):
            _retryAt = retryAt(failure.retryAfter);
          case ApiError(code: 'validation'):
            _newError = sentence(failure.message);
          default:
            _formError = sentence(failure.message);
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final meter = strengthStatus(
      _strength.strength,
      _id,
      lengthOk: newPasswordError(_new.text) == null,
    );
    return _form(_newError == null ? meter : null);
  }

  Widget _form(
    ({int? score, String? label, List<FieldNote> notes})? meter,
  ) => AuthForm(
    id: _id,
    onBack: () => leaveTo(context, Paths.account),
    eyebrow: 'ACCOUNT',
    title: 'Change password',
    sub: 'Changing it logs you out on every other device.',
    dock: [
      Button.primary(
        id: '$_id.change-password',
        label: 'Change password',
        loading: _busy,
        loadingLabel: 'Changing password',
        rateLimitedUntil: _retryAt,
        expand: true,
        onPressed: _change,
      ),
    ],
    children: [
      if (_offline) const NetworkErrorNotice(screenId: _id),
      if (_formError case final message?)
        FormErrorNotice(screenId: _id, message: message),
      AutofillGroup(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            FieldGap(
              child: SolarisTextField(
                id: '$_id.current-password',
                kind: TextFieldKind.password,
                controller: _current,
                label: 'Current password',
                errorText: _currentError,
                onChanged: (_) {
                  if (_currentError != null) {
                    setState(() => _currentError = null);
                  }
                },
                readOnly: _busy,
                textInputAction: TextInputAction.next,
                autofillHints: _busy ? null : const [AutofillHints.password],
              ),
            ),
            SolarisTextField(
              id: '$_id.new-password',
              kind: TextFieldKind.password,
              controller: _new,
              label: 'New password',
              helperText: meter == null || meter.notes.isEmpty
                  ? 'At least 10 characters.'
                  : null,
              errorText: _newError,
              strength: meter?.score,
              strengthLabel: meter?.label,
              notes: meter?.notes ?? const [],
              onChanged: (value) {
                if (_newError != null) setState(() => _newError = null);
                final me = AppScope.of(context).session.me;
                _strength.update(
                  value,
                  email: me?.email,
                  username: me?.username,
                );
              },
              readOnly: _busy,
              textInputAction: TextInputAction.done,
              autofillHints: _busy ? null : const [AutofillHints.newPassword],
              onSubmitted: (_) => _change(),
            ),
          ],
        ),
      ),
    ],
  );
}
