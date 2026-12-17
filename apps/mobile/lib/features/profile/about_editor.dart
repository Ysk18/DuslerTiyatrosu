import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'parts.dart';

const _id = ScreenIds.aboutEditor;

/// The longest display name and bio (FR-07.2), as on the server.
const nameLimit = 50;
const bioLimit = 300;

/// Name and bio (M-PROFILE-04, FR-07.2). Opened from the lobby with the lobby as `extra`;
/// without it the editor reads the signed-in user's lobby. Both may stay empty: an empty name
/// is saved as no name and the cinema shows the username (BG-PROF-06, UI-173). A refusal by the
/// content filter keeps the text (FR-14.1); leaving with changes asks first.
class AboutEditorScreen extends StatefulWidget {
  const AboutEditorScreen({super.key, this.lobby});

  final LobbyDto? lobby;

  @override
  State<AboutEditorScreen> createState() => _AboutEditorScreenState();
}

class _AboutEditorScreenState extends State<AboutEditorScreen> {
  final _name = TextEditingController();
  final _bio = TextEditingController();
  Load<LobbyDto> _lobby = const Loading();
  String _savedName = '';
  String _savedBio = '';
  bool _saving = false;
  String? _nameError;
  String? _bioError;
  String? _banner;
  DateTime? _retryAt;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    final lobby = widget.lobby;
    if (lobby != null) {
      _fill(lobby);
    } else {
      unawaited(_load());
    }
  }

  @override
  void dispose() {
    _name.dispose();
    _bio.dispose();
    super.dispose();
  }

  void _fill(LobbyDto lobby) {
    _savedName = lobby.displayName ?? '';
    _savedBio = lobby.bio ?? '';
    _name.text = _savedName;
    _bio.text = _savedBio;
    _lobby = Ready(lobby);
  }

  Future<void> _load() async {
    setState(() => _lobby = const Loading());
    final api = AppScope.of(context).api;
    final result = await load(() async {
      final username = await myUsername(context);
      return api.profile.lobby(username: username);
    });
    if (!mounted) return;
    setState(() {
      if (result case Ready(:final data)) {
        _fill(data);
      } else {
        _lobby = result;
      }
    });
  }

  bool get _dirty => _name.text != _savedName || _bio.text != _savedBio;

  String? get _changedFields {
    final name = _name.text != _savedName;
    final bio = _bio.text != _savedBio;
    if (name && bio) return 'name and bio';
    if (name) return 'name';
    if (bio) return 'bio';
    return null;
  }

  Future<void> _leave() async {
    if (_dirty && !await _confirmLeave()) return;
    if (mounted) leaveScreen<void>(context);
  }

  Future<bool> _confirmLeave() => showConfirmation(
    context,
    id: '$_id.discard-dialog',
    title: 'Leave without saving?',
    text:
        'You changed your ${_changedFields ?? 'name and bio'}. Leave without saving?',
    confirmLabel: 'Leave',
    cancelLabel: 'Keep editing',
  );

  Future<void> _save() async {
    final name = _name.text.trim();
    final bio = _bio.text.trim();
    String? nameError;
    String? bioError;
    if (name.characters.length > nameLimit) {
      nameError = 'Use at most $nameLimit characters.';
    }
    if (bio.characters.length > bioLimit) {
      bioError = 'Use at most $bioLimit characters.';
    }
    setState(() {
      _nameError = nameError;
      _bioError = bioError;
      _banner = null;
    });
    if (nameError != null || bioError != null) return;
    setState(() => _saving = true);
    try {
      await AppScope.of(context).api.profile.setAbout(
        // A blank name removes it (BG-PROF-06): the cinema then shows the username.
        body: AboutRequest(
          displayName: name.isEmpty ? null : name,
          bio: bio.isEmpty ? null : bio,
        ),
      );
      if (!mounted) return;
      _savedName = _name.text;
      _savedBio = _bio.text;
      showToast(context, 'Your lobby is saved');
      leaveScreen(context, result: true);
    } on DioException catch (error) {
      final apiError = ApiError.from(error);
      if (!mounted) return;
      setState(() {
        _retryAt = retryAt(apiError);
        if (isRefusal(apiError)) {
          final message = apiError.message;
          final aboutName = message.toLowerCase().contains('name');
          final field = aboutName ? 'name' : 'bio';
          final text =
              'This $field can\'t be saved yet: ${refusalReason(message)}. Your '
              'text is still here, so you can edit it.';
          if (aboutName) {
            _nameError = text;
          } else {
            _bioError = text;
          }
        } else if (apiError.status != 429) {
          _banner = "Couldn't save. Your text is still here.";
        }
      });
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final lobby = _lobby;
    return switch (lobby) {
      Loading() => const LoadingScreen(id: _id, title: 'Name and bio'),
      Hidden() => const HiddenScreen(id: _id),
      Failed() => FailedScreen(id: _id, title: 'Name and bio', onRetry: _load),
      Ready(:final data) => _form(data),
    };
  }

  Widget _form(LobbyDto lobby) {
    final colors = context.colors;
    final type = context.type;
    return PopScope(
      canPop: !_dirty,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) unawaited(_leave());
      },
      child: SolarisScaffold(
        id: _id,
        appBar: SolarisAppBar(
          id: _id,
          title: 'Name and bio',
          leading: AppBarLeading.close,
          onBack: _leave,
          trailing: Button.primary(
            id: '$_id.save',
            label: 'Save',
            loading: _saving,
            loadingLabel: 'Saving',
            rateLimitedUntil: _retryAt,
            onPressed: _save,
          ),
        ),
        body: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (_banner != null) ...[
              FormBanner(id: '$_id.banner', text: _banner!),
              const SizedBox(height: SolarisSpacing.s4),
            ],
            SolarisTextField(
              id: '$_id.name',
              label: 'Display name',
              controller: _name,
              maxLength: nameLimit,
              textCapitalization: TextCapitalization.words,
              helperText: _savedName.trim().isEmpty
                  ? 'No name yet: your cinema shows your username.'
                  : null,
              errorText: _nameError,
              onChanged: (_) => setState(() => _nameError = null),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            SolarisTextField(
              id: '$_id.bio',
              label: 'Bio',
              controller: _bio,
              kind: TextFieldKind.multiline,
              minLines: 4,
              maxLines: 8,
              maxLength: bioLimit,
              alwaysShowCounter: true,
              hint: 'A line about your taste',
              errorText: _bioError,
              onChanged: (_) => setState(() => _bioError = null),
            ),
            const SizedBox(height: SolarisSpacing.s5),
            Text(
              'USERNAME',
              style: type.monoS.copyWith(
                color: colors.textTertiary,
                letterSpacing: 0.9,
              ),
            ),
            const SizedBox(height: SolarisSpacing.s1),
            EntryRow(
              id: '$_id.username',
              icon: Symbols.alternate_email_rounded,
              label: '@${lobby.username}',
              detail: 'Change username in Account settings',
              onTap: () => unawaited(context.push(Paths.changeUsername)),
            ),
          ],
        ),
      ),
    );
  }
}
