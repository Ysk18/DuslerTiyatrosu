import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'chat_data.dart';

/// What the composer hands over: the text and, for a spoiler, its film (`null`: no film).
typedef Draft = ({String text, bool spoiler, FilmCardDto? film});

/// Writing a message (FR-11.8), optionally tagged as a spoiler with its film (FR-11.11). The
/// room sends it; a refusal comes back through [refusal] and the text through [restore].
class Composer extends StatefulWidget {
  const Composer({
    super.key,
    required this.screenId,
    required this.onSend,
    this.refusal,
    this.onEdited,
  });

  final String screenId;

  /// Sends the draft; the composer clears at once (the room shows it as Sending).
  final void Function(Draft draft) onSend;

  /// Why the last message was refused, shown above the field.
  final String? refusal;

  /// The user changed the text after a refusal.
  final VoidCallback? onEdited;

  @override
  State<Composer> createState() => ComposerState();
}

class ComposerState extends State<Composer> {
  final _text = TextEditingController();
  bool _spoiler = false;
  FilmCardDto? _film;

  /// Puts a refused draft back, so the user can edit it (copy.md: "Your text is still here").
  void restore(Draft draft) {
    setState(() {
      _text.text = draft.text;
      _spoiler = draft.spoiler;
      _film = draft.film;
    });
  }

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  int get _length => _text.text.characters.length;
  bool get _tooLong => _length > ChatLimits.messageMax;
  bool get _canSend => _text.text.trim().isNotEmpty && !_tooLong;

  void _send() {
    if (!_canSend) return;
    widget.onSend((text: _text.text, spoiler: _spoiler, film: _film));
    setState(() {
      _text.clear();
      _spoiler = false;
      _film = null;
    });
  }

  Future<void> _toggleSpoiler() async {
    if (_spoiler) {
      setState(() {
        _spoiler = false;
        _film = null;
      });
      return;
    }
    final choice = await showModalBottomSheet<_SpoilerChoice>(
      context: context,
      showDragHandle: true,
      isScrollControlled: true,
      builder: (_) => _FilmPicker(screenId: widget.screenId),
    );
    if (choice == null || !mounted) return;
    setState(() {
      _spoiler = true;
      _film = choice.film;
    });
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final id = widget.screenId;
    final showCount = _length >= ChatLimits.counterFrom;
    return Material(
      color: palette.surface1,
      child: SafeArea(
        top: false,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s2,
            SolarisSpacing.s2,
            SolarisSpacing.s2,
            SolarisSpacing.s2,
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              if (widget.refusal != null)
                _Note(
                  id: '$id.refusal',
                  text: widget.refusal!,
                  color: palette.dangerText,
                ),
              if (_tooLong)
                _Note(
                  id: '$id.too-long',
                  text: 'Messages can be up to 2,000 characters.',
                  color: palette.warningText,
                ),
              if (_spoiler)
                Align(
                  alignment: Alignment.centerLeft,
                  child: TestId(
                    '$id.spoiler-chip',
                    child: InputChip(
                      avatar: Icon(
                        Icons.visibility_off_outlined,
                        color: palette.spoilerText,
                      ),
                      label: Text(
                        _film == null ? 'Spoiler' : 'Spoiler: ${_film!.title}',
                      ),
                      onDeleted: _toggleSpoiler,
                      deleteButtonTooltipMessage: 'Remove spoiler tag',
                    ),
                  ),
                ),
              Row(
                crossAxisAlignment: CrossAxisAlignment.end,
                children: [
                  TestId(
                    '$id.spoiler',
                    child: IconButton(
                      isSelected: _spoiler,
                      icon: const Icon(Icons.visibility_off_outlined),
                      selectedIcon: Icon(
                        Icons.visibility_off,
                        color: palette.spoilerText,
                      ),
                      tooltip: _spoiler
                          ? 'Remove spoiler tag'
                          : 'Tag as spoiler',
                      onPressed: _toggleSpoiler,
                    ),
                  ),
                  Expanded(
                    child: TestId(
                      '$id.composer',
                      child: TextField(
                        controller: _text,
                        minLines: 1,
                        maxLines: 5,
                        textCapitalization: TextCapitalization.sentences,
                        onChanged: (_) {
                          setState(() {});
                          if (widget.refusal != null) widget.onEdited?.call();
                        },
                        decoration: InputDecoration(
                          hintText: _spoiler
                              ? 'Spoiler message, blurred for others'
                              : 'Message',
                        ),
                      ),
                    ),
                  ),
                  TestId(
                    '$id.send',
                    child: IconButton.filled(
                      icon: const Icon(Icons.send),
                      tooltip: 'Send',
                      onPressed: _canSend ? _send : null,
                    ),
                  ),
                ],
              ),
              if (showCount)
                Padding(
                  padding: const EdgeInsets.only(
                    top: SolarisSpacing.s1,
                    right: SolarisSpacing.s2,
                  ),
                  child: Text(
                    '${grouped(_length)} / ${grouped(ChatLimits.messageMax)}',
                    textAlign: TextAlign.end,
                    style: theme.bodySmall?.copyWith(
                      color: _tooLong
                          ? palette.dangerText
                          : palette.warningText,
                    ),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}

class _Note extends StatelessWidget {
  const _Note({required this.id, required this.text, required this.color});

  final String id;
  final String text;
  final Color color;

  @override
  Widget build(BuildContext context) => TestId(
    id,
    child: Semantics(
      liveRegion: true,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(
          SolarisSpacing.s2,
          0,
          SolarisSpacing.s2,
          SolarisSpacing.s2,
        ),
        child: Text(
          text,
          style: Theme.of(context).textTheme.bodySmall?.copyWith(color: color),
        ),
      ),
    ),
  );
}

class _SpoilerChoice {
  const _SpoilerChoice(this.film);

  final FilmCardDto? film;
}

/// "Spoiler about which film?" (M-CHAT-10.spoiler-pick-the-film). The tag also works without a
/// film, as on the web, for films the catalogue does not have.
class _FilmPicker extends StatefulWidget {
  const _FilmPicker({required this.screenId});

  final String screenId;

  @override
  State<_FilmPicker> createState() => _FilmPickerState();
}

class _FilmPickerState extends State<_FilmPicker> {
  final _query = TextEditingController();
  Timer? _debounce;
  int _search = 0;
  List<FilmCardDto> _films = const [];
  FilmCardDto? _picked;
  bool _failed = false;

  @override
  void dispose() {
    _debounce?.cancel();
    _query.dispose();
    super.dispose();
  }

  void _onChanged(String _) {
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 300), _find);
  }

  Future<void> _find() async {
    final query = _query.text.trim();
    final search = ++_search;
    if (query.isEmpty) {
      setState(() => _films = const []);
      return;
    }
    try {
      final answer = await AppScope.of(context).api.catalog
          .searchFilms(q: query);
      if (!mounted || search != _search) return;
      setState(() {
        _films = answer.films;
        _failed = false;
      });
    } on DioException {
      if (mounted && search == _search) setState(() => _failed = true);
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final id = widget.screenId;
    return SafeArea(
      child: Padding(
        padding: EdgeInsets.fromLTRB(
          SolarisSpacing.s4,
          0,
          SolarisSpacing.s4,
          SolarisSpacing.s4 + MediaQuery.viewInsetsOf(context).bottom,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text('Spoiler about which film?', style: theme.titleLarge),
            const SizedBox(height: SolarisSpacing.s3),
            TestId(
              '$id.spoiler-search',
              child: TextField(
                controller: _query,
                autofocus: true,
                onChanged: _onChanged,
                decoration: const InputDecoration(
                  prefixIcon: Icon(Icons.search),
                  hintText: 'Search films',
                ),
              ),
            ),
            if (_failed)
              Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                child: Text(
                  "Couldn't search films. Try again.",
                  style: theme.bodySmall?.copyWith(color: palette.dangerText),
                ),
              ),
            ConstrainedBox(
              constraints: BoxConstraints(
                maxHeight: MediaQuery.sizeOf(context).height * 0.35,
              ),
              child: ListView(
                shrinkWrap: true,
                children: [
                  for (final film in _films.take(8))
                    TestId(
                      '$id.spoiler-film.${film.id}',
                      child: ListTile(
                        contentPadding: EdgeInsets.zero,
                        selected: _picked?.id == film.id,
                        title: Text(film.title),
                        subtitle: film.releaseYear == null
                            ? null
                            : Text('${film.releaseYear}'),
                        trailing: _picked?.id == film.id
                            ? const Icon(Icons.check_circle)
                            : null,
                        onTap: () => setState(() => _picked = film),
                      ),
                    ),
                ],
              ),
            ),
            const SizedBox(height: SolarisSpacing.s3),
            TestId(
              '$id.tag-spoiler',
              child: FilledButton(
                onPressed: () =>
                    Navigator.of(context).pop(_SpoilerChoice(_picked)),
                child: const Text('Tag as spoiler'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
