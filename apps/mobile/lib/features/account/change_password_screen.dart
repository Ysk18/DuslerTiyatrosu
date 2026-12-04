import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/auth/models/change_password_request.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/api/auth_interceptor.dart';
import '../auth/auth_parts.dart';

const _id = ScreenIds.changePassword;

/// M-ACCOUNT-03 Change password (FR-01.13, FR-01.2): `POST /api/auth/password/change`. Every
/// other session ends, this one stays. Pops `true` on success, so M-ACCOUNT-01 shows
/// "Password changed. Other devices were logged out." (M-ACCOUNT-03.password-changed).
///
/// A wrong current password answers `401`. The request is sent once
/// ([AuthInterceptor.sendOnce]): a refresh and a second try would use two of the five attempts
/// (SEC-MOB-06), so an access token about to expire is refreshed before the call instead. The
/// `401` is shown here, and the user stays logged in.
class ChangePasswordScreen extends StatefulWidget {
  const ChangePasswordScreen({super.key});

  @override
  State<ChangePasswordScreen> createState() => _ChangePasswordScreenState();
}

class _ChangePasswordScreenState extends State<ChangePasswordScreen> {
  final _current = TextEditingController();
  final _new = TextEditingController();
  final _wait = Countdown();
  bool _busy = false;
  String? _currentError;
  String? _newError;

  @override
  void initState() {
    super.initState();
    _wait.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _current.dispose();
    _new.dispose();
    _wait.dispose();
    super.dispose();
  }

  Future<void> _change() async {
    if (_busy || _wait.running) return;
    setState(() {
      _currentError = _current.text.isEmpty
          ? 'Enter your current password.'
          : null;
      _newError = newPasswordError(_new.text);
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
      if (mounted) context.pop(true);
    } on DioException catch (error) {
      if (!mounted) return;
      // The session ended before the call: the router shows Log in or the suspended screen.
      // Only the interceptor cancels here: this screen uses no `CancelToken`. If it ever gets
      // one, tell its cancel apart from this one.
      if (error.type == DioExceptionType.cancel) {
        setState(() => _busy = false);
        return;
      }
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        switch (failure) {
          case ApiError(status: 401):
            _currentError = 'Your current password is incorrect.';
          case ApiError(code: 'rate_limited'):
            _wait.start(failure.retryAfter ?? const Duration(seconds: 60));
          default:
            _newError = sentence(failure.message);
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final waiting = _wait.running;
    return AuthForm(
      id: _id,
      eyebrow: 'ACCOUNT',
      title: 'Change password',
      sub: 'Changing it logs you out on every other device.',
      dock: [
        SubmitButton(
          id: '$_id.change-password',
          label: waiting
              ? 'Try again in ${formatWait(_wait.remaining)}'
              : 'Change password',
          busy: _busy,
          icon: waiting ? Icons.timer_outlined : null,
          onPressed: waiting ? null : _change,
        ),
      ],
      children: [
        AutofillGroup(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              PasswordField(
                id: '$_id.current-password',
                showId: '$_id.show-current-password',
                controller: _current,
                label: 'Current password',
                error: _currentError,
                readOnly: _busy,
                textInputAction: TextInputAction.next,
              ),
              PasswordField(
                id: '$_id.new-password',
                showId: '$_id.show-new-password',
                controller: _new,
                label: 'New password',
                helper: 'At least 10 characters.',
                error: _newError,
                readOnly: _busy,
                autofillHints: const [AutofillHints.newPassword],
                onSubmitted: (_) => _change(),
              ),
            ],
          ),
        ),
      ],
    );
  }
}
