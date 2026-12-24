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

/// A name and a bio as typed; blank means none.
typedef AboutText = ({String name, String bio});

/// Name and bio edited as part of the cinema's edit mode: the editor hands them back
/// ([AboutText]) and the cinema's Save sends them. The errors are those of that Save.
class AboutDraft {
  const AboutDraft(this.lobby, {this.nameError, this.bioError});

  /// The lobby as the edit mode shows it.
  final LobbyDto lobby;
  final String? nameError;
  final String? bioError;
}

AboutText aboutOf(LobbyDto lobby) =>
    (name: lobby.displayName ?? '', bio: lobby.bio ?? '');

/// Saves [text]. A blank name removes it (BG-PROF-06): the cinema then shows the username.
Future<void> sendAbout(SolarisApi api, AboutText text) {
  final name = text.name.trim();
  final bio = text.bio.trim();
  return api.profile.setAbout(
    body: AboutRequest(
      displayName: name.isEmpty ? null : name,
      bio: bio.isEmpty ? null : bio,
    ),
  );
}

/// What a refused [text] was refused for ([nameError] or [bioError]) and what is saved now.
typedef AboutRefusal = ({String? nameError, String? bioError, AboutText saved});

/// The field the refusal [error] is about. The filter reads name and bio as one text and names
/// neither, so when both changed the name is sent once more with the [saved] bio: refused again it
/// was the name, accepted it was the bio (and the name is saved).
Future<AboutRefusal> aboutRefusal(
  SolarisApi api, {
  required AboutText text,
  required AboutText saved,
  required ApiError error,
}) async {
  AboutRefusal refused(String field, {AboutText? now}) {
    final reason =
        "This $field can't be saved yet: ${refusalReason(error.message)}. Your "
        'text is still here, so you can edit it.';
    return (
      nameError: field == 'name' ? reason : null,
      bioError: field == 'bio' ? reason : null,
      saved: now ?? saved,
    );
  }

  final message = error.message.toLowerCase();
  if (message.contains('name')) return refused('name');
  if (message.contains('bio')) return refused('bio');
  if (text.bio.trim() == saved.bio.trim()) return refused('name');
  if (text.name.trim() == saved.name.trim()) return refused('bio');
  final AboutText nameOnly = (name: text.name, bio: saved.bio);
  try {
    await sendAbout(api, nameOnly);
  } on DioException catch (again) {
    if (isRefusal(ApiError.from(again))) return refused('name');
    rethrow;
  }
  return refused('bio', now: nameOnly);
}

/// Name and bio (M-PROFILE-04, FR-07.2). Opened from the lobby with the lobby as `extra`;
/// without it the editor reads the signed-in user's lobby. Both may stay empty: an empty name
/// is saved as no name and the cinema shows the username (BG-PROF-06, UI-173). A refusal by the
/// content filter keeps the text (FR-14.1); leaving with changes asks first.
class AboutEditorScreen extends StatefulWidget {
  const AboutEditorScreen({super.key, this.lobby, this.draft});

  final LobbyDto? lobby;
  final AboutDraft? draft;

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
    final draft = widget.draft;
    final lobby = draft?.lobby ?? widget.lobby;
    _nameError = draft?.nameError;
    _bioError = draft?.bioError;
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
    final AboutText text = (name: name, bio: bio);
    if (widget.draft != null) {
      leaveScreen<AboutText>(context, result: text);
      return;
    }
    setState(() => _saving = true);
    final api = AppScope.of(context).api;
    try {
      await sendAbout(api, text);
      if (!mounted) return;
      _savedName = _name.text;
      _savedBio = _bio.text;
      showToast(context, 'Your lobby is saved');
      leaveScreen(context, result: true);
    } on DioException catch (error) {
      var apiError = ApiError.from(error);
      AboutRefusal? refusal;
      if (isRefusal(apiError)) {
        try {
          refusal = await aboutRefusal(
            api,
            text: text,
            saved: (name: _savedName, bio: _savedBio),
            error: apiError,
          );
        } on DioException catch (again) {
          apiError = ApiError.from(again);
        }
      }
      if (!mounted) return;
      setState(() {
        _retryAt = retryAt(apiError);
        if (refusal != null) {
          _savedName = refusal.saved.name;
          _savedBio = refusal.saved.bio;
          _nameError = refusal.nameError;
          _bioError = refusal.bioError;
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
