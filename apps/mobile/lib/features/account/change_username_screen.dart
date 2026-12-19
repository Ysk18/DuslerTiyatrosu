import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/users/models/change_username_request.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../auth/auth_parts.dart';

const _id = ScreenIds.changeUsername;

/// M-ACCOUNT-02 Change username (FR-01.14, FR-01.3): `PATCH /api/users/me/username`. The old name
/// is free at once. A taken name is reported on save (`409`): the API has no availability check.
class ChangeUsernameScreen extends StatefulWidget {
  const ChangeUsernameScreen({super.key});

  @override
  State<ChangeUsernameScreen> createState() => _ChangeUsernameScreenState();
}

class _ChangeUsernameScreenState extends State<ChangeUsernameScreen> {
  final _username = TextEditingController();
  final _wait = Countdown();
  bool _prefilled = false;
  bool _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _wait.addListener(() => setState(() {}));
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_prefilled) {
      _prefilled = true;
      _username.text = AppScope.of(context).session.me?.username ?? '';
    }
  }

  @override
  void dispose() {
    _username.dispose();
    _wait.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    if (_busy || _wait.running) return;
    final problem = usernameError(_username.text);
    setState(() => _error = problem);
    if (problem != null) return;
    setState(() => _busy = true);
    final scope = AppScope.of(context);
    try {
      final me = await scope.api.users.changeUsername(
        body: ChangeUsernameRequest(username: _username.text),
      );
      scope.session.updateMe(me);
      if (mounted) context.pop();
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        switch (failure) {
          // The name is taken, or the account is verified and keeps its name (SR-34); the
          // API's message says which.
          case ApiError(status: 409):
            _error = failure.message.isEmpty
                ? 'That username is taken.'
                : sentence(failure.message);
          case ApiError(code: 'rate_limited'):
            _wait.start(failure.retryAfter ?? const Duration(seconds: 60));
          case ApiError(code: 'validation')
              when failure.message.contains('lowercase letters'):
            _error = 'Use 3–30 lowercase letters, numbers or _.';
          default:
            _error = sentence(failure.message);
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
      title: 'Change username',
      sub: 'Your old @ becomes free for others to take.',
      dock: [
        SubmitButton(
          id: '$_id.save',
          label: waiting
              ? 'Try again in ${formatWait(_wait.remaining)}'
              : 'Save username',
          busy: _busy,
          icon: waiting ? Icons.timer_outlined : null,
          onPressed: waiting ? null : _save,
        ),
      ],
      children: [
        AuthField(
          id: '$_id.username',
          controller: _username,
          label: 'Username',
          prefix: '@',
          helper: 'Lowercase a–z, 0–9 and _',
          error: _error,
          readOnly: _busy,
          autocorrect: false,
          autofillHints: const [AutofillHints.newUsername],
          inputFormatters: [lowercase],
          textInputAction: TextInputAction.done,
          onSubmitted: (_) => _save(),
        ),
      ],
    );
  }
}
