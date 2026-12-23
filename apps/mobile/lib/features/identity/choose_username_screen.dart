import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/session_controller.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';

const _id = ScreenIds.chooseUsername;

/// M-AUTH-06 Pick your username, only after a first Google sign-in: the API generated a neutral
/// name (`cinema_` and digits, nothing of the e-mail; SR-28); the user keeps it or picks
/// another, then goes on to the app. No Back: the account exists, and the router holds this
/// screen until the user continues. The marquee shows the name as the cinema will. There is no
/// live availability check (no API route); a taken name is reported on Continue (`409`).
class ChooseUsernameScreen extends StatefulWidget {
  const ChooseUsernameScreen({super.key, required this.session});

  final SessionController session;

  @override
  State<ChooseUsernameScreen> createState() => _ChooseUsernameScreenState();
}

class _ChooseUsernameScreenState extends State<ChooseUsernameScreen> {
  late final _username = TextEditingController(
    text: widget.session.me?.username ?? '',
  )..addListener(_typed);
  DateTime? _retryAt;
  bool _busy = false;
  String? _error;

  void _typed() => setState(() {});

  @override
  void dispose() {
    _username.dispose();
    super.dispose();
  }

  Future<void> _continue() async {
    if (_busy) return;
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
            _retryAt = retryAt(failure.retryAfter);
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
    final colors = context.colors;
    final type = context.type;
    final name = _username.text.trim();
    return AuthForm(
      id: _id,
      back: false,
      eyebrow: 'ONE LAST THING',
      title: 'Pick your username',
      sub:
          "It's how people find your cinema. Keep our suggestion or make it "
          'yours. You can change it later.',
      dock: [
        Button.primary(
          id: '$_id.continue',
          label: 'Continue to Solaris',
          loading: _busy,
          loadingLabel: 'Saving',
          rateLimitedUntil: _retryAt,
          expand: true,
          onPressed: _continue,
        ),
      ],
      children: [
        FieldGap(
          child: SolarisTextField(
            id: '$_id.username',
            controller: _username,
            label: 'Username',
            prefixText: '@',
            helperText: '3–30 characters: a–z, 0–9 and _',
            errorText: _error,
            readOnly: _busy,
            autofillHints: _busy ? null : const [AutofillHints.newUsername],
            inputFormatters: [lowercase],
            textInputAction: TextInputAction.done,
            onSubmitted: (_) => _continue(),
          ),
        ),
        const SizedBox(height: SolarisSpacing.s2),
        // The cinema's marquee, as it will read (decorative; the field is the source).
        ExcludeSemantics(
          child: Container(
            padding: const EdgeInsets.all(SolarisSpacing.s5),
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(SolarisRadius.l),
              gradient: LinearGradient(
                begin: Alignment.topCenter,
                end: Alignment.bottomCenter,
                colors: [colors.accentContainer, colors.surface1],
              ),
            ),
            child: Column(
              children: [
                Text(
                  "YOUR CINEMA'S MARQUEE",
                  style: type.monoS.copyWith(color: colors.textSecondary),
                ),
                const SizedBox(height: SolarisSpacing.s3),
                Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: SolarisSpacing.s4,
                    vertical: SolarisSpacing.s2,
                  ),
                  decoration: BoxDecoration(
                    color: colors.surface0,
                    borderRadius: BorderRadius.circular(SolarisRadius.xs),
                    border: Border.all(color: colors.textPrimary, width: 2),
                  ),
                  child: Column(
                    children: [
                      Text(
                        'NOW OPEN',
                        style: type.monoS.copyWith(color: colors.accentText),
                      ),
                      Text(
                        '@${name.isEmpty ? '…' : name}'.toUpperCase(),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: type.displayM,
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }
}
