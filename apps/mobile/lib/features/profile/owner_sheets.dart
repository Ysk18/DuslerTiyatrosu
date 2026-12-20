import 'package:flutter/material.dart';

import '../../api/generated/catalog/models/film_card_dto.dart';
import '../../api/generated/profile/models/list_request.dart';
import '../../api/generated/profile/models/profile_film_card.dart';
import '../../api/generated/profile/models/profile_person_dto.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import 'profile_parts.dart';

/// A catalogue film as the profile screens show it.
ProfileFilmCard profileCard(FilmCardDto film) => ProfileFilmCard(
  id: film.id,
  title: film.title,
  posterPath: film.posterPath,
  releaseYear: film.releaseYear,
  directors: [
    for (final director in film.directors)
      ProfilePersonDto(id: director.id, name: director.name),
  ],
  turkishDate: false,
);

/// Searches the catalogue (`GET /api/films?q=`) in a bottom sheet and returns the chosen
/// film; [id] is the sheet's test id.
Future<ProfileFilmCard?> pickFilm(
  BuildContext context, {
  required String id,
  String label = 'Search films',
}) => showModalBottomSheet<ProfileFilmCard>(
  context: context,
  useRootNavigator: true,
  isScrollControlled: true,
  showDragHandle: true,
  builder: (_) =>
      _FilmSearchSheet(id: id, label: label, scope: AppScope.of(context)),
);

class _FilmSearchSheet extends StatefulWidget {
  const _FilmSearchSheet({
    required this.id,
    required this.label,
    required this.scope,
  });

  final String id;
  final String label;
  final AppScope scope;

  @override
  State<_FilmSearchSheet> createState() => _FilmSearchSheetState();
}

class _FilmSearchSheetState extends State<_FilmSearchSheet> {
  final _query = TextEditingController();
  List<ProfileFilmCard>? _results;
  String? _error;
  var _busy = false;

  @override
  void dispose() {
    _query.dispose();
    super.dispose();
  }

  Future<void> _search() async {
    final text = _query.text.trim();
    if (text.isEmpty || _busy) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final page = await widget.scope.api.catalog.searchFilms(q: text);
      if (mounted) {
        setState(() => _results = page.films.map(profileCard).toList());
      }
    } catch (error) {
      if (mounted) {
        setState(
          () => _error = failureText(error, "Couldn't search. Try again."),
        );
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final results = _results;
    final id = widget.id;
    return TestId(
      id,
      child: Padding(
        padding: EdgeInsets.only(
          left: SolarisSpacing.s4,
          right: SolarisSpacing.s4,
          bottom: MediaQuery.viewInsetsOf(context).bottom + SolarisSpacing.s4,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                Expanded(
                  child: TestId(
                    '$id.query',
                    child: TextField(
                      controller: _query,
                      autofocus: true,
                      maxLength: 100,
                      textInputAction: TextInputAction.search,
                      decoration: InputDecoration(
                        labelText: widget.label,
                        counterText: '',
                      ),
                      onSubmitted: (_) => _search(),
                    ),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                TestId(
                  '$id.search',
                  child: IconButton.filled(
                    tooltip: 'Search',
                    onPressed: _busy ? null : _search,
                    icon: const Icon(Icons.search),
                  ),
                ),
              ],
            ),
            ErrorLine(_error),
            if (results != null && results.isEmpty)
              const EmptyState(title: 'No films found'),
            if (results != null && results.isNotEmpty)
              Flexible(
                child: ListView(
                  shrinkWrap: true,
                  children: [
                    for (final film in results)
                      TestId(
                        '$id.result-${film.id}',
                        child: ListTile(
                          contentPadding: EdgeInsets.zero,
                          leading: ProfilePoster(
                            film: film,
                            width: SolarisSpacing.s8,
                          ),
                          title: Text(film.title),
                          subtitle: film.releaseYear == null
                              ? null
                              : Text('${film.releaseYear}'),
                          onTap: () => Navigator.of(context).pop(film),
                        ),
                      ),
                  ],
                ),
              ),
          ],
        ),
      ),
    );
  }
}

/// New list or Edit list (M-LISTS-03): title (1–100) and an optional description (up to 1000).
/// Both pass the content filter on the server; a refusal keeps the texts. [save] gets what to
/// send; the sheet closes with `true` once it succeeded.
Future<bool> editListTexts(
  BuildContext context, {
  required String heading,
  required Future<void> Function(ListRequest texts) save,
  String title = '',
  String? description,
}) async {
  final saved = await showModalBottomSheet<bool>(
    context: context,
    useRootNavigator: true,
    isScrollControlled: true,
    showDragHandle: true,
    builder: (_) => _ListTextsSheet(
      heading: heading,
      save: save,
      title: title,
      description: description ?? '',
    ),
  );
  return saved ?? false;
}

class _ListTextsSheet extends StatefulWidget {
  const _ListTextsSheet({
    required this.heading,
    required this.save,
    required this.title,
    required this.description,
  });

  final String heading;
  final Future<void> Function(ListRequest texts) save;
  final String title;
  final String description;

  @override
  State<_ListTextsSheet> createState() => _ListTextsSheetState();
}

class _ListTextsSheetState extends State<_ListTextsSheet> {
  late final _title = TextEditingController(text: widget.title);
  late final _description = TextEditingController(text: widget.description);
  var _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _title.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _title.dispose();
    _description.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    final description = _description.text.trim();
    try {
      await widget.save(
        ListRequest(
          title: _title.text.trim(),
          description: description.isEmpty ? null : _description.text,
        ),
      );
      if (mounted) Navigator.of(context).pop(true);
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _error = failureText(
          error,
          "Couldn't save. Your changes are still here. Try again.",
        );
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    const id = ScreenIds.listEditor;
    return TestId(
      id,
      child: Padding(
        padding: EdgeInsets.only(
          left: SolarisSpacing.s4,
          right: SolarisSpacing.s4,
          bottom: MediaQuery.viewInsetsOf(context).bottom + SolarisSpacing.s4,
        ),
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(
                widget.heading,
                style: Theme.of(context).textTheme.titleLarge,
              ),
              const SizedBox(height: SolarisSpacing.s3),
              TestId(
                '$id.title',
                child: TextField(
                  controller: _title,
                  autofocus: true,
                  maxLength: 100,
                  decoration: const InputDecoration(labelText: 'Title'),
                ),
              ),
              TestId(
                '$id.description',
                child: TextField(
                  controller: _description,
                  maxLength: 1000,
                  minLines: 2,
                  maxLines: 5,
                  decoration: const InputDecoration(
                    labelText: 'Description · optional',
                  ),
                ),
              ),
              ErrorLine(_error),
              Wrap(
                alignment: WrapAlignment.end,
                spacing: SolarisSpacing.s2,
                children: [
                  TestId(
                    '$id.cancel',
                    child: TextButton(
                      onPressed: () => Navigator.of(context).pop(false),
                      child: const Text('Cancel'),
                    ),
                  ),
                  TestId(
                    '$id.save',
                    child: FilledButton(
                      onPressed: _busy || _title.text.trim().isEmpty
                          ? null
                          : _submit,
                      child: Text(_busy ? 'Saving…' : 'Save list'),
                    ),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}
