import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'discover_screen.dart';

/// M-CHAT-06 · Join with code (FR-11.3–FR-11.5): the 8-character code, upper case with the
/// dash added; a code-shaped clipboard is offered with Paste. A wrong, expired or revoked code
/// gets the one "Invalid invite code" message; a full room says so.
class JoinCodeScreen extends StatefulWidget {
  const JoinCodeScreen({super.key});

  @override
  State<JoinCodeScreen> createState() => _JoinCodeScreenState();
}

class _JoinCodeScreenState extends State<JoinCodeScreen> {
  static const id = ScreenIds.joinWithCode;

  final _code = TextEditingController();
  String? _clipboard;
  String? _error;
  DateTime? _waitUntil;
  var _joining = false;

  @override
  void initState() {
    super.initState();
    _code.addListener(_changed);
    unawaited(_readClipboard());
  }

  @override
  void dispose() {
    _code.dispose();
    super.dispose();
  }

  void _changed() {
    if (_error != null) setState(() => _error = null);
    setState(() {});
  }

  Future<void> _readClipboard() async {
    try {
      final data = await Clipboard.getData(Clipboard.kTextPlain);
      final text = data?.text?.trim() ?? '';
      final clean = cleanCode(text);
      final shaped =
          clean.length == codeLength && text.length <= codeLength + 1;
      if (mounted && shaped) setState(() => _clipboard = clean);
    } on Object {
      // No clipboard on this device: nothing to offer.
    }
  }

  void _paste() {
    final code = _clipboard;
    if (code == null) return;
    _code.value = TextEditingValue(
      text: showCode(code),
      selection: TextSelection.collapsed(offset: showCode(code).length),
    );
  }

  Future<void> _join() async {
    final code = cleanCode(_code.text);
    if (code.length != codeLength) {
      setState(() => _error = 'Enter all 8 characters.');
      return;
    }
    setState(() {
      _joining = true;
      _error = null;
    });
    try {
      final membership = await AppScope.of(context).api.chat
          .joinWithCode(body: api.JoinWithCodeRequest(code: code));
      if (mounted) joinedRoom(context, membership.room);
    } on Object catch (raw) {
      if (!mounted) return;
      final error = apiErrorOf(raw);
      setState(() {
        if (error.status == 422 || error.status == 404) {
          _error = invalidCode;
        } else if (error.status == 409) {
          _error = roomFull;
        } else if (error.status == 429) {
          _waitUntil = DateTime.now().add(
            error.retryAfter ?? const Duration(minutes: 1),
          );
        } else {
          _error = errorText(error);
        }
      });
    } finally {
      if (mounted) setState(() => _joining = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final clipboard = _clipboard;
    return SolarisScaffold(
      id: id,
      appBar: const SolarisAppBar(
        id: id,
        title: 'Join with code',
        leading: AppBarLeading.close,
      ),
      bottomAction: Button(
        id: '$id.join',
        label: 'Join room',
        loading: _joining,
        loadingLabel: 'Joining',
        rateLimitedUntil: _waitUntil,
        onPressed: _joining ? null : () => unawaited(_join()),
        expand: true,
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(
            'Ask a member for the 8-character code. Letters are not case sensitive.',
            style: type.bodyL.copyWith(color: colors.textSecondary),
          ),
          const SizedBox(height: SolarisSpacing.s4),
          SolarisTextField(
            id: '$id.code',
            label: 'Invite code',
            kind: TextFieldKind.codeLarge,
            hint: 'XXXX-XXXX',
            controller: _code,
            errorText: _error,
            autofocus: true,
            textCapitalization: TextCapitalization.characters,
            textInputAction: TextInputAction.go,
            keyboardType: TextInputType.visiblePassword,
            inputFormatters: [_CodeFormatter()],
            onSubmitted: (_) => unawaited(_join()),
          ),
          if (clipboard != null) ...[
            const SizedBox(height: SolarisSpacing.s3),
            Container(
              padding: const EdgeInsets.fromLTRB(
                SolarisSpacing.s4,
                SolarisSpacing.s2,
                SolarisSpacing.s2,
                SolarisSpacing.s2,
              ),
              decoration: BoxDecoration(
                color: colors.surface1,
                borderRadius: BorderRadius.circular(SolarisRadius.m),
                border: Border.all(color: colors.outlineStrong),
              ),
              child: Row(
                children: [
                  Icon(
                    Symbols.content_paste_rounded,
                    size: 20,
                    color: colors.textSecondary,
                  ),
                  const SizedBox(width: SolarisSpacing.s3),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          'From your clipboard',
                          style: type.labelM.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                        Text(showCode(clipboard), style: type.titleM),
                      ],
                    ),
                  ),
                  Button.secondary(
                    id: '$id.paste',
                    label: 'Paste',
                    onPressed: _paste,
                  ),
                ],
              ),
            ),
          ],
        ],
      ),
    );
  }
}

/// Upper case, letters and digits only, at most 8, shown as `XXXX-XXXX`.
class _CodeFormatter extends TextInputFormatter {
  @override
  TextEditingValue formatEditUpdate(
    TextEditingValue oldValue,
    TextEditingValue newValue,
  ) {
    final clean = cleanCode(newValue.text);
    final text = clean.length > 4
        ? '${clean.substring(0, 4)}-${clean.substring(4)}'
        : clean;
    return TextEditingValue(
      text: text,
      selection: TextSelection.collapsed(offset: text.length),
    );
  }
}
