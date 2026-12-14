import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'chat_data.dart';

/// M-CHAT-06: joining a private room with an invite code (FR-11.3, FR-11.4). Letters are not
/// case sensitive; the dash is added for the user. Paste code takes it from the clipboard.
class JoinWithCodeScreen extends StatefulWidget {
  const JoinWithCodeScreen({super.key});

  @override
  State<JoinWithCodeScreen> createState() => _JoinWithCodeScreenState();
}

class _JoinWithCodeScreenState extends State<JoinWithCodeScreen> {
  static const _id = ScreenIds.joinWithCode;

  final _field = TextEditingController();
  bool _clipboard = false;
  String? _error;
  bool _joining = false;

  String get _code => normalizeInviteCode(_field.text);

  @override
  void initState() {
    super.initState();
    _readClipboard();
  }

  @override
  void dispose() {
    _field.dispose();
    super.dispose();
  }

  /// Only asks whether the clipboard holds text: reading it waits for the user's tap, so the
  /// app never reads it unasked (and iOS shows no paste prompt on opening the screen).
  Future<void> _readClipboard() async {
    try {
      final hasText = await Clipboard.hasStrings();
      if (mounted && hasText) setState(() => _clipboard = true);
    } on PlatformException {
      // No clipboard access: the user types the code.
    }
  }

  Future<void> _paste() async {
    String? code;
    try {
      code = inviteCodeIn(
        (await Clipboard.getData(Clipboard.kTextPlain))?.text,
      );
    } on PlatformException {
      code = null;
    }
    if (!mounted) return;
    if (code == null) {
      setState(() {
        _clipboard = false;
        _error = "The clipboard doesn't hold an invite code.";
      });
      return;
    }
    final shown = showInviteCode(code);
    _field.value = TextEditingValue(
      text: shown,
      selection: TextSelection.collapsed(offset: shown.length),
    );
    setState(() {
      _clipboard = false;
      _error = null;
    });
  }

  Future<void> _join() async {
    if (_code.length != ChatLimits.inviteCodeLength || _joining) return;
    final api = AppScope.of(context).api;
    setState(() {
      _joining = true;
      _error = null;
    });
    try {
      final membership = await api.chat.joinWithCode(
        body: JoinWithCodeRequest(code: _code),
      );
      if (!mounted) return;
      context.pushReplacement(Routes.roomOf(membership.room));
    } on DioException catch (error) {
      if (!mounted) return;
      setState(() {
        _joining = false;
        // Wrong, expired, revoked and removed-user codes all answer the same (#56, question 29).
        _error = ApiError.from(error).status == 422
            ? 'Invalid invite code. Check it with the person who sent it.'
            : joinErrorText(error);
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final ready = _code.length == ChatLimits.inviteCodeLength && !_joining;
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(
          leading: TestId(
            '$_id.close',
            child: IconButton(
              icon: const Icon(Icons.close),
              tooltip: 'Close',
              onPressed: () => context.pop(),
            ),
          ),
          title: const Text('Join with code'),
        ),
        body: ListView(
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          children: [
            Text(
              'Ask a member for the 8-character code. Letters are not case sensitive.',
              style: theme.bodyLarge?.copyWith(color: palette.textSecondary),
            ),
            const SizedBox(height: SolarisSpacing.s5),
            TestId(
              '$_id.code',
              child: TextField(
                controller: _field,
                autofocus: true,
                autocorrect: false,
                enableSuggestions: false,
                textCapitalization: TextCapitalization.characters,
                textInputAction: TextInputAction.go,
                inputFormatters: [_InviteCodeFormatter()],
                onChanged: (_) => setState(() => _error = null),
                onSubmitted: (_) => _join(),
                style: SolarisText.monoS.copyWith(
                  fontSize: theme.headlineSmall?.fontSize,
                  letterSpacing: SolarisSpacing.s1,
                ),
                decoration: InputDecoration(
                  labelText: 'Invite code',
                  hintText: 'XXXX-XXXX',
                  errorText: _error,
                  errorMaxLines: 3,
                ),
              ),
            ),
            if (_clipboard) ...[
              const SizedBox(height: SolarisSpacing.s3),
              Align(
                alignment: Alignment.centerLeft,
                child: TestId(
                  '$_id.paste',
                  child: ActionChip(
                    avatar: const Icon(Icons.content_paste),
                    label: const Text('Paste code'),
                    onPressed: _paste,
                  ),
                ),
              ),
            ],
            const SizedBox(height: SolarisSpacing.s6),
            TestId(
              '$_id.join',
              child: FilledButton(
                onPressed: ready ? _join : null,
                child: Text(_joining ? 'Joining…' : 'Join'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// Capitals, no spaces, and the dash after the fourth character: `k7q2m` → `K7Q2-M`.
class _InviteCodeFormatter extends TextInputFormatter {
  @override
  TextEditingValue formatEditUpdate(
    TextEditingValue oldValue,
    TextEditingValue newValue,
  ) {
    final code = normalizeInviteCode(newValue.text);
    final shown = showInviteCode(code);
    return TextEditingValue(
      text: shown,
      selection: TextSelection.collapsed(offset: shown.length),
    );
  }
}
