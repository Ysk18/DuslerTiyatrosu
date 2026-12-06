import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/users/models/change_username_request.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/session_controller.dart';
import 'auth_parts.dart';

const _id = ScreenIds.chooseUsername;

/// M-AUTH-06 Pick your username, only after a first Google sign-in: the API generated a name
/// from the Google e-mail; the user keeps it or picks another, then goes on to the app. No back
/// button: the account exists, the router holds this screen until the user continues.
class ChooseUsernameScreen extends StatefulWidget {
  const ChooseUsernameScreen({super.key, required this.session});

  final SessionController session;

  @override
  State<ChooseUsernameScreen> createState() => _ChooseUsernameScreenState();
}

class _ChooseUsernameScreenState extends State<ChooseUsernameScreen> {
  late final _username = TextEditingController(
    text: widget.session.me?.username ?? '',
  );
  final _wait = Countdown();
  bool _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _wait.addListener(_onWait);
  }

  void _onWait() => setState(() {});

  @override
  void dispose() {
    _username.dispose();
    _wait.dispose();
    super.dispose();
  }

  Future<void> _continue() async {
    if (_busy || _wait.running) return;
    final name = _username.text.trim();
    if (name == widget.session.me?.username) {
      widget.session.finishChoosingUsername();
      return;
    }
    final problem = usernameError(name);
    setState(() => _error = problem);
    if (problem != null) return;
    setState(() => _busy = true);
    final scope = AppScope.of(context);
    try {
      final me = await scope.api.users.changeUsername(
        body: ChangeUsernameRequest(username: name),
      );
      widget.session.updateMe(me);
      widget.session.finishChoosingUsername();
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        switch (failure) {
          case ApiError(status: 409):
            _error = 'That username is taken.';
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
      back: false,
      eyebrow: 'ONE LAST THING',
      title: 'Pick your username',
      sub:
          "It's how people find your cinema. Keep our suggestion or make it "
          'yours. You can change it later.',
      dock: [
        SubmitButton(
          id: '$_id.continue',
          label: waiting
              ? 'Try again in ${formatWait(_wait.remaining)}'
              : 'Continue to Solaris',
          busy: _busy,
          icon: waiting ? Icons.timer_outlined : null,
          onPressed: waiting ? null : _continue,
        ),
      ],
      children: [
        AuthField(
          id: '$_id.username',
          controller: _username,
          label: 'Username',
          prefix: '@',
          helper: '3–30 characters: a–z, 0–9 and _',
          error: _error,
          readOnly: _busy,
          autofillHints: const [AutofillHints.newUsername],
          autocorrect: false,
          inputFormatters: [lowercase],
          textInputAction: TextInputAction.done,
          onSubmitted: (_) => _continue(),
        ),
      ],
    );
  }
}
