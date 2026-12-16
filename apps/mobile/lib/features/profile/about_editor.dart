import 'package:flutter/material.dart';

import '../../api/generated/profile/models/about_request.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import 'profile_parts.dart';

/// The longest display name, in characters (FR-07.3; the server's `MAX_DISPLAY_NAME_CHARS`).
const maxDisplayNameChars = 50;

/// The longest bio, in characters (FR-07.3; the server's `MAX_BIO_CHARS`).
const maxBioChars = 300;

/// Edit name and bio (M-PROFILE-04, FR-07.3): a display name of 1–50 characters on one line
/// and a bio of up to 300 (blank removes it), saved with `PUT /api/profiles/me/about`. The
/// server's content filter may refuse them; the sheet then shows its reason and keeps the
/// texts. Closes with `true` once saved.
Future<bool> editAbout(
  BuildContext context, {
  required String name,
  String? bio,
}) async {
  final saved = await showModalBottomSheet<bool>(
    context: context,
    useRootNavigator: true,
    isScrollControlled: true,
    useSafeArea: true,
    // Leaving goes through Cancel, back or the barrier, which ask before dropping changes.
    enableDrag: false,
    builder: (_) =>
        _AboutSheet(name: name, bio: bio ?? '', scope: AppScope.of(context)),
  );
  return saved ?? false;
}

class _AboutSheet extends StatefulWidget {
  const _AboutSheet({
    required this.name,
    required this.bio,
    required this.scope,
  });

  final String name;
  final String bio;
  final AppScope scope;

  @override
  State<_AboutSheet> createState() => _AboutSheetState();
}

class _AboutSheetState extends State<_AboutSheet> {
  static const _id = ScreenIds.aboutEditor;
  static const _failed =
      "Couldn't save. Your changes are still here. Try again.";

  late final _name = TextEditingController(text: widget.name);
  late final _bio = TextEditingController(text: widget.bio);
  var _busy = false;
  var _retry = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _name.addListener(_changed);
    _bio.addListener(_changed);
  }

  void _changed() => setState(() {});

  @override
  void dispose() {
    _name.dispose();
    _bio.dispose();
    super.dispose();
  }

  bool get _dirty => _name.text != widget.name || _bio.text != widget.bio;

  bool get _valid {
    final name = _name.text.trim().runes.length;
    return name > 0 &&
        name <= maxDisplayNameChars &&
        _bio.text.trim().runes.length <= maxBioChars;
  }

  Future<void> _save() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await widget.scope.api.profile.setAbout(
        body: AboutRequest(
          displayName: _name.text.trim(),
          bio: _bio.text.trim().isEmpty ? null : _bio.text,
        ),
      );
      if (mounted) Navigator.of(context).pop(true);
    } catch (error) {
      if (!mounted) return;
      final message = failureText(error, _failed);
      setState(() {
        _busy = false;
        _retry = message == _failed;
        _error = message;
      });
    }
  }

  void _cancel() {
    if (_dirty) {
      _leave();
    } else {
      Navigator.of(context).pop(false);
    }
  }

  Future<void> _leave() async {
    final discard = await confirm(
      context,
      id: '$_id.discard-dialog',
      title: 'Discard changes?',
      text: 'You changed your name or bio. Leave without saving?',
      action: 'Discard',
      cancel: 'Keep editing',
    );
    if (discard && mounted) Navigator.of(context).pop(false);
  }

  @override
  Widget build(BuildContext context) {
    return PopScope(
      canPop: !_busy && !_dirty,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop && !_busy) _leave();
      },
      child: TestId(
        _id,
        child: Padding(
          padding: EdgeInsets.only(
            left: SolarisSpacing.s4,
            right: SolarisSpacing.s4,
            top: SolarisSpacing.s4,
            bottom: MediaQuery.viewInsetsOf(context).bottom + SolarisSpacing.s4,
          ),
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Semantics(
                  header: true,
                  child: Text(
                    'Name and bio',
                    style: Theme.of(context).textTheme.titleLarge,
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s3),
                TestId(
                  '$_id.name',
                  child: TextField(
                    controller: _name,
                    enabled: !_busy,
                    maxLength: maxDisplayNameChars,
                    textInputAction: TextInputAction.next,
                    decoration: InputDecoration(
                      labelText: 'Display name',
                      counterText:
                          '${_name.text.runes.length} / $maxDisplayNameChars',
                    ),
                  ),
                ),
                TestId(
                  '$_id.bio',
                  child: TextField(
                    controller: _bio,
                    enabled: !_busy,
                    maxLength: maxBioChars,
                    minLines: 3,
                    maxLines: 6,
                    keyboardType: TextInputType.multiline,
                    decoration: InputDecoration(
                      labelText: 'Bio',
                      counterText: '${_bio.text.runes.length} / $maxBioChars',
                    ),
                  ),
                ),
                ErrorLine(_error),
                Wrap(
                  alignment: WrapAlignment.end,
                  spacing: SolarisSpacing.s2,
                  children: [
                    TestId(
                      '$_id.cancel',
                      child: TextButton(
                        onPressed: _busy ? null : _cancel,
                        child: const Text('Cancel'),
                      ),
                    ),
                    TestId(
                      '$_id.save',
                      child: FilledButton(
                        onPressed: _busy || !_valid ? null : _save,
                        child: Text(
                          _busy
                              ? 'Saving…'
                              : _retry
                              ? 'Try again'
                              : 'Save',
                        ),
                      ),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
