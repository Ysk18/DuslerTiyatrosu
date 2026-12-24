/// The sheets of the room screen: the long-press menu, the spoiler film picker and New….
library;

import 'dart:async';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../app/app_scope.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'widgets.dart';

/// One action of a menu sheet; its test id is `<screen>.menu.<key>`.
class MenuEntry {
  const MenuEntry(this.key, this.icon, this.label, {this.danger = false});

  final String key;
  final IconData icon;
  final String label;
  final bool danger;
}

/// A menu as a bottom sheet, with the message quoted on top when there is one. Answers the
/// chosen entry's key, or null.
Future<String?> showMessageMenu(
  BuildContext context, {
  required String id,
  required List<MenuEntry> entries,
  String? author,
  String? quote,
}) => showSolarisSheet<String>(
  context: context,
  builder: (sheet) {
    final colors = sheet.colors;
    final type = sheet.type;
    return SolarisBottomSheet(
      id: '$id.menu',
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          if (quote != null && quote.isNotEmpty)
            Container(
              margin: const EdgeInsets.only(bottom: SolarisSpacing.s2),
              padding: const EdgeInsets.all(SolarisSpacing.s3),
              decoration: BoxDecoration(
                color: colors.surface2,
                borderRadius: BorderRadius.circular(SolarisRadius.m),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  if (author != null)
                    Text(
                      author,
                      style: type.labelM.copyWith(color: colors.textSecondary),
                    ),
                  Text(
                    quote,
                    maxLines: 4,
                    overflow: TextOverflow.ellipsis,
                    style: type.bodyL,
                  ),
                ],
              ),
            ),
          for (final entry in entries)
            withTestId(
              '$id.menu.${entry.key}',
              InkWell(
                onTap: () => Navigator.of(sheet).pop(entry.key),
                borderRadius: BorderRadius.circular(SolarisRadius.m),
                child: ConstrainedBox(
                  constraints: const BoxConstraints(minHeight: 52),
                  child: Row(
                    children: [
                      const SizedBox(width: SolarisSpacing.s1),
                      Icon(
                        entry.icon,
                        color: entry.danger
                            ? colors.dangerText
                            : colors.textPrimary,
                      ),
                      const SizedBox(width: SolarisSpacing.s4),
                      Expanded(
                        child: Text(
                          entry.label,
                          style: (entry.danger ? type.labelL : type.bodyL)
                              .copyWith(
                                color: entry.danger
                                    ? colors.dangerText
                                    : colors.textPrimary,
                              ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  },
);

/// The film a spoiler is about.
typedef SpoilerFilm = ({int id, String title});

/// "Spoiler about which film?": search a film, pick it, "Tag as spoiler".
Future<SpoilerFilm?> showSpoilerPicker(
  BuildContext context, {
  required String id,
  List<SpoilerFilm> talkedAbout = const [],
}) => showSolarisSheet<SpoilerFilm>(
  context: context,
  builder: (sheet) =>
      _SpoilerPicker(id: '$id.spoiler-film', talkedAbout: talkedAbout),
);

class _SpoilerPicker extends StatefulWidget {
  const _SpoilerPicker({required this.id, required this.talkedAbout});

  final String id;

  /// The films that this room's spoilers are about, newest first.
  final List<SpoilerFilm> talkedAbout;

  @override
  State<_SpoilerPicker> createState() => _SpoilerPickerState();
}

class _SpoilerPickerState extends State<_SpoilerPicker> {
  final _query = TextEditingController();
  List<({int id, String title, int? year})> _films = const [];
  SpoilerFilm? _chosen;
  Timer? _debounce;
  var _searching = false;

  /// What the last finished search was for, when it found nothing.
  String? _nothingFor;
  String? _problem;

  @override
  void dispose() {
    _debounce?.cancel();
    _query.dispose();
    super.dispose();
  }

  void _typed(String text) {
    _debounce?.cancel();
    _debounce = Timer(
      const Duration(milliseconds: 300),
      () => unawaited(_search(text)),
    );
  }

  Future<void> _search(String text) async {
    final query = text.trim();
    if (query.length < 2) {
      setState(() {
        _films = const [];
        _nothingFor = null;
        _problem = null;
      });
      return;
    }
    setState(() {
      _searching = true;
      _problem = null;
    });
    try {
      final page = await AppScope.of(context).api.catalog.searchFilms(q: query);
      if (!mounted || _query.text.trim() != query) return;
      setState(() {
        _films = [
          for (final film in page.films.take(6))
            (id: film.id, title: film.title, year: film.releaseYear),
        ];
        _nothingFor = _films.isEmpty ? query : null;
      });
    } on Object catch (error) {
      if (mounted && _query.text.trim() == query) {
        setState(() {
          _films = const [];
          _nothingFor = null;
          _problem = errorText(apiErrorOf(error));
        });
      }
    } finally {
      if (mounted) setState(() => _searching = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final chosen = _chosen;
    final suggest =
        _query.text.trim().length < 2 && widget.talkedAbout.isNotEmpty;
    final shown = suggest
        ? [
            for (final film in widget.talkedAbout.take(4))
              (id: film.id, title: film.title, year: null),
          ]
        : _films;
    return SolarisBottomSheet(
      id: widget.id,
      title: 'Spoiler about which film?',
      text: 'Readers see "Spoiler: {film}" and reveal it themselves.'
          .replaceAll('{film}', chosen?.title ?? 'the film'),
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          SolarisTextField(
            id: '${widget.id}.search',
            label: 'Film',
            hint: 'Search films',
            kind: TextFieldKind.search,
            controller: _query,
            onChanged: _typed,
            textInputAction: TextInputAction.search,
            onSubmitted: (text) => unawaited(_search(text)),
          ),
          if (_searching)
            const Padding(
              padding: EdgeInsets.all(SolarisSpacing.s3),
              child: Center(child: CircularProgressIndicator()),
            ),
          if (_problem ??
                  switch (_nothingFor) {
                    final query? => 'Nothing for "$query"',
                    null => null,
                  }
              case final text?)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
              child: Semantics(
                liveRegion: true,
                child: Text(
                  text,
                  style: type.bodyM.copyWith(
                    color: _problem == null
                        ? colors.textSecondary
                        : colors.dangerText,
                  ),
                ),
              ),
            ),
          if (suggest) const SectionLabel('Talked about in this room'),
          for (final film in shown)
            withTestId(
              '${widget.id}.film.${film.id}',
              Semantics(
                inMutuallyExclusiveGroup: true,
                checked: chosen?.id == film.id,
                child: InkWell(
                  onTap: () => setState(
                    () => _chosen = (id: film.id, title: film.title),
                  ),
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(minHeight: 52),
                    child: Row(
                      children: [
                        Icon(
                          chosen?.id == film.id
                              ? Symbols.radio_button_checked_rounded
                              : Symbols.radio_button_unchecked_rounded,
                          color: chosen?.id == film.id
                              ? colors.accentText
                              : colors.textTertiary,
                        ),
                        const SizedBox(width: SolarisSpacing.s3),
                        Expanded(
                          child: Text(
                            film.title,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: type.bodyL,
                          ),
                        ),
                        if (film.year != null)
                          Text(
                            '${film.year}',
                            style: type.bodyM.copyWith(
                              color: colors.textSecondary,
                            ),
                          ),
                      ],
                    ),
                  ),
                ),
              ),
            ),
        ],
      ),
      actions: [
        Button(
          id: '${widget.id}.tag',
          label: 'Tag as spoiler',
          icon: Symbols.visibility_off_rounded,
          onPressed: chosen == null
              ? null
              : () => Navigator.of(context).pop(chosen),
          disabledReason: chosen == null ? 'Pick the film first.' : null,
          expand: true,
        ),
      ],
    );
  }
}
