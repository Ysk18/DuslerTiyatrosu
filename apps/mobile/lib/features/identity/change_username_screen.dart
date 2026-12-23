import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import 'checks.dart';
import 'parts.dart';

const _id = ScreenIds.changeUsername;

/// M-ACCOUNT-02 Change username (FR-01.14, FR-01.3): `PATCH /api/users/me/username`. The old name
/// is free at once. The same availability check as sign-up runs 400 ms after typing stops
/// ("Available", or why not; BG-ID-01); the current name is not asked. Save still decides (`409`).
class ChangeUsernameScreen extends StatefulWidget {
  const ChangeUsernameScreen({super.key});

  @override
  State<ChangeUsernameScreen> createState() => _ChangeUsernameScreenState();
}

class _ChangeUsernameScreenState extends State<ChangeUsernameScreen> {
  final _username = TextEditingController();
  bool _prefilled = false;
  bool _busy = false;
  DateTime? _retryAt;
  String? _error;

  /// A server answer that belongs to no field (UI-130).
  String? _formError;

  /// The name the account has now: Save waits for another one (UI-058).
  String _current = '';

  late final _check = UsernameChecker(
    (name) => AppScope.of(context).api.users.usernameAvailable(username: name),
  );

  @override
  void initState() {
    super.initState();
    _check.addListener(_checked);
  }

  void _checked() => setState(() {});

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_prefilled) {
      _prefilled = true;
      _current = AppScope.of(context).session.me?.username ?? '';
      _username.text = _current;
    }
  }

  @override
  void dispose() {
    _check.dispose();
    _username.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    if (_busy) return;
    final problem = usernameError(_username.text);
    setState(() {
      _error = problem;
      _formError = null;
    });
    if (problem != null) return;
    setState(() => _busy = true);
    final scope = AppScope.of(context);
    try {
      final me = await scope.api.users.changeUsername(
        body: ChangeUsernameRequest(username: _username.text),
      );
      scope.session.updateMe(me);
      // The account screen says "Username saved." (UI-058).
      if (mounted) leaveTo(context, Paths.account, result: true);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        switch (failure) {
          // A verified account keeps its name (SR-34): its own code, `403 forbidden` (#407).
          case ApiError(status: 403, code: 'forbidden'):
            _error = 'A verified account keeps its username. Ask an admin if it needs to change.';
          case ApiError(status: 409):
            _error = 'That username is taken.';
          case ApiError(code: 'rate_limited'):
            _retryAt = retryAt(failure.retryAfter);
          case ApiError(code: 'validation')
              when failure.message.contains('lowercase letters'):
            _error = 'Use 3–30 lowercase letters, numbers or _.';
          default:
            _formError = sentence(failure.message);
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final check = _check.check;
    final error =
        _error ??
        (check.state == UsernameState.unavailable ? check.message : null);
    final status = error == null
        ? usernameStatus(context, check, _id)
        : (notes: const <FieldNote>[], trailing: null);
    return _form(error, status);
  }

  Widget _form(
    String? error,
    ({List<FieldNote> notes, Widget? trailing}) status,
  ) => AuthForm(
    id: _id,
    onBack: () => leaveTo(context, Paths.account),
    eyebrow: 'ACCOUNT',
    title: 'Change username',
    sub: 'Your old @ becomes free for others to take.',
    dock: [
      Button.primary(
        id: '$_id.save',
        label: 'Save username',
        loading: _busy,
        loadingLabel: 'Saving',
        rateLimitedUntil: _retryAt,
        expand: true,
        onPressed: _username.text == _current ? null : _save,
      ),
    ],
    children: [
      if (_formError != null)
        FormErrorNotice(screenId: _id, message: _formError!),
      SolarisTextField(
        id: '$_id.username',
        controller: _username,
        label: 'Username',
        prefixText: '@',
        helperText: 'Lowercase a–z, 0–9 and _',
        errorText: error,
        notes: status.notes,
        trailing: status.trailing,
        readOnly: _busy,
        autofillHints: _busy ? null : const [AutofillHints.newUsername],
        inputFormatters: [lowercase],
        textInputAction: TextInputAction.done,
        onChanged: (value) {
          setState(() => _error = null);
          _check.update(
            value,
            skip: value == _current || usernameError(value) != null,
          );
        },
        onSubmitted: (_) => _username.text == _current ? null : _save(),
      ),
    ],
  );
}
