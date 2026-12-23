import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/session_controller.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'checks.dart';
import 'parts.dart';

const _id = ScreenIds.chooseUsername;

/// M-AUTH-06 Pick your username, only after a first Google sign-in: the API generated a neutral
/// name (`cinema_` and digits, nothing of the e-mail; SR-28); the user keeps it or picks
/// another, then goes on to the app. No Back: the account exists, and the router holds this
/// screen until the user continues. The marquee shows the name as the cinema will. The
/// server checks a new name while it is typed (BG-ID-01); a taken one keeps "NOW OPEN" off the marquee
/// and offers names that are free. Continue decides (`409`).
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

  late final _check = UsernameChecker(
    (name) => AppScope.of(context).api.users.usernameAvailable(username: name),
  )..addListener(_checked);
  String _checkedName = '';

  /// Free names like the taken one, and the name they were looked for.
  List<String> _free = const [];
  String _freeFor = '';

  String get _name => _username.text.trim();
  bool get _suggested => _name == widget.session.me?.username;

  void _typed() {
    if (_name == _checkedName) return; // Only the cursor moved.
    setState(() {
      _checkedName = _name;
      _error = null;
    });
    _check.update(_name, skip: _suggested || usernameError(_name) != null);
  }

  void _checked() {
    setState(() {});
    if (_check.check.state == UsernameState.unavailable) {
      unawaited(_findFree(_name));
    }
  }

  /// Up to three free names made from a taken one, each asked for first.
  Future<void> _findFree(String taken) async {
    if (_freeFor == taken || usernameError(taken) != null) return;
    setState(() {
      _freeFor = taken;
      _free = const [];
    });
    final users = AppScope.of(context).api.users;
    final free = <String>[];
    try {
      for (final ending in ['_films', '_cinema', 'watches', '_movies']) {
        final name = '$taken$ending';
        if (free.length == 3 || usernameError(name) != null) continue;
        final answer = await users.usernameAvailable(username: name);
        if (!mounted || _freeFor != taken) return;
        if (answer.available) free.add(name);
      }
    } on Object {
      // Without an answer nothing is offered.
    }
    if (mounted && _freeFor == taken) setState(() => _free = free);
  }

  void _take(String name) {
    _username.value = TextEditingValue(
      text: name,
      selection: TextSelection.collapsed(offset: name.length),
    );
  }

  @override
  void initState() {
    super.initState();
    _checkedName = _name;
  }

  @override
  void dispose() {
    _check.dispose();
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
            unawaited(_findFree(name));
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
    final name = _name;
    final check = _check.check;
    final error =
        _error ??
        (check.state == UsernameState.unavailable ? check.message : null);
    final status = _suggested
        ? (
            notes: const [
              FieldNote(
                FieldNoteTone.ok,
                'Suggested for you · available',
                id: '$_id.username-suggested',
              ),
            ],
            trailing: Icon(
              Symbols.check_circle_rounded,
              size: 22,
              color: colors.successText,
            ) as Widget?,
          )
        : usernameStatus(context, check, _id);
    final open =
        error == null && (_suggested || check.state == UsernameState.available);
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
            errorText: error,
            notes: error == null ? status.notes : const [],
            trailing: error == null ? status.trailing : null,
            readOnly: _busy,
            autofillHints: _busy ? null : const [AutofillHints.newUsername],
            inputFormatters: [lowercase],
            textInputAction: TextInputAction.done,
            onSubmitted: (_) => _continue(),
          ),
        ),
        if (error != null && _freeFor == name && _free.isNotEmpty) ...[
          Text(
            'Available instead',
            style: type.labelM.copyWith(color: colors.textSecondary),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Wrap(
            spacing: SolarisSpacing.s2,
            runSpacing: SolarisSpacing.s2,
            children: [
              for (final (index, free) in _free.indexed)
                SolarisChip(
                  id: '$_id.free-${index + 1}',
                  label: '@$free',
                  onTap: () => _take(free),
                ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s4),
        ],
        const SizedBox(height: SolarisSpacing.s2),
        // The cinema's marquee, as it will read (decorative; the field is the source); not for a
        // name that cannot be used (M-AUTH-06.choose-username-taken).
        if (error == null)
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
                        // Only for a name that is free.
                        if (open)
                          Text(
                            'NOW OPEN',
                            style: type.monoS.copyWith(
                              color: colors.accentText,
                            ),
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
