import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/profile/models/diary_entry_dto.dart';
import '../../api/generated/profile/models/list_summary_dto.dart';
import '../../api/generated/profile/models/profile_film_card.dart';
import '../../api/generated/profile/models/shelf_film_dto.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'owner_sheets.dart';
import 'profile_parts.dart';

const _sorts = {
  'watched': 'Last watched',
  'rating': 'Rating',
  'release': 'Release year',
};

/// The years a shelf can be filtered by: this year and the fifteen before it.
List<int> _recentYears() {
  final now = DateTime.now().year;
  return [for (var n = 0; n < 16; n++) now - n];
}

/// The Watched shelf: each logged film once (FR-07.6), sorted and filtered by year.
class ShelvesTab extends StatefulWidget {
  const ShelvesTab({super.key, required this.screen, required this.username});

  final String screen;
  final String username;

  @override
  State<ShelvesTab> createState() => _ShelvesTabState();
}

class _ShelvesTabState extends State<ShelvesTab> {
  String _sort = 'watched';
  int? _year;

  @override
  Widget build(BuildContext context) {
    final api = AppScope.of(context).api.profile;
    final screen = widget.screen;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Wrap(
          spacing: SolarisSpacing.s4,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            TestId(
              '$screen.sort',
              child: DropdownButton<String>(
                value: _sort,
                hint: const Text('Sort by'),
                onChanged: (value) => setState(() => _sort = value ?? _sort),
                items: [
                  for (final MapEntry(:key, :value) in _sorts.entries)
                    DropdownMenuItem(value: key, child: Text(value)),
                ],
              ),
            ),
            TestId(
              '$screen.year',
              child: DropdownButton<int?>(
                value: _year,
                onChanged: (value) => setState(() => _year = value),
                items: [
                  const DropdownMenuItem(value: null, child: Text('Any year')),
                  for (final year in _recentYears())
                    DropdownMenuItem(value: year, child: Text('$year')),
                ],
              ),
            ),
          ],
        ),
        const SizedBox(height: SolarisSpacing.s3),
        PagedSection<ShelfFilmDto>(
          key: ValueKey('$_sort-$_year'),
          screen: screen,
          hiddenText: '${widget.username} keeps this section private.',
          fetch: (page) async {
            final answer = await api.shelves(
              username: widget.username,
              sort: _sort,
              year: _year,
              page: page,
            );
            return PageOf(answer.films, hasMore: answer.hasMore);
          },
          empty: const EmptyState(
            title: 'Nothing on this shelf yet',
            text: 'Log a film and it lands on this shelf.',
          ),
          builder: (context, items) => PosterGrid(
            count: items.length,
            tile: (context, index, width) {
              final item = items[index];
              final rating = item.rating;
              return TestId(
                '$screen.shelf-${item.film.id}',
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    FilmLink(
                      film: item.film,
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          ProfilePoster(film: item.film, width: width),
                          FilmCaption(film: item.film),
                        ],
                      ),
                    ),
                    if (rating != null) Stars(rating: rating),
                  ],
                ),
              );
            },
          ),
        ),
      ],
    );
  }
}

/// The diary, newest first (FR-08.5), with the reviews (FR-08.3). Read-only here: "Open diary"
/// leads to the diary screen (M-DIARY-04) with the year and month filter and, for the owner, the
/// log, edit, review and delete actions. The tab is read again when the diary closes.
class DiaryTab extends StatefulWidget {
  const DiaryTab({
    super.key,
    required this.screen,
    required this.username,
    this.own = false,
  });

  /// The caller's own cinema: their spoiler reviews are not veiled for them.
  final bool own;

  final String screen;
  final String username;

  @override
  State<DiaryTab> createState() => _DiaryTabState();
}

class _DiaryTabState extends State<DiaryTab> {
  /// Bumped after the diary screen closes, so the entries are read again.
  var _version = 0;

  Future<void> _openDiary() async {
    await context.push(
      Uri(
        path: Routes.diary,
        queryParameters: {'user': widget.username},
      ).toString(),
    );
    if (mounted) setState(() => _version += 1);
  }

  @override
  Widget build(BuildContext context) {
    final api = AppScope.of(context).api.profile;
    final screen = widget.screen;
    final username = widget.username;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Align(
          alignment: Alignment.centerLeft,
          child: TestId(
            '$screen.open-diary',
            child: TextButton.icon(
              onPressed: _openDiary,
              icon: const Icon(Icons.menu_book_outlined),
              label: const Text('Open diary'),
            ),
          ),
        ),
        PagedSection<DiaryEntryDto>(
          key: ValueKey(_version),
          screen: screen,
          hiddenText: '$username keeps this section private.',
          fetch: (page) async {
            final answer = await api.diary(username: username, page: page);
            return PageOf(answer.entries, hasMore: answer.hasMore);
          },
          empty: const EmptyState(title: 'No diary entries yet'),
          builder: (context, items) => Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              for (final entry in items)
                _DiaryRow(screen: screen, entry: entry, own: widget.own),
            ],
          ),
        ),
      ],
    );
  }
}

class _DiaryRow extends StatelessWidget {
  const _DiaryRow({
    required this.screen,
    required this.entry,
    required this.own,
  });

  final String screen;
  final DiaryEntryDto entry;
  final bool own;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    final film = entry.film;
    final year = film.releaseYear;
    final rating = entry.rating;
    final review = entry.review;
    final id = '$screen.entry-${entry.id}';
    return TestId(
      id,
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // The title beside it is the button a screen reader hears.
            ExcludeSemantics(
              child: FilmLink(
                film: film,
                child: ProfilePoster(
                  film: film,
                  width: SolarisSize.posterSWidth,
                ),
              ),
            ),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  FilmLink(
                    film: film,
                    child: Text.rich(
                      TextSpan(
                        text: film.title,
                        style: text.titleSmall,
                        children: [
                          if (year != null)
                            TextSpan(
                              text: ' · $year',
                              style: TextStyle(color: palette.textSecondary),
                            ),
                        ],
                      ),
                    ),
                  ),
                  const SizedBox(height: SolarisSpacing.s1),
                  Wrap(
                    spacing: SolarisSpacing.s3,
                    runSpacing: SolarisSpacing.s1,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: [
                      Text(
                        watchDate(entry.watchedOn),
                        style: TextStyle(color: palette.textSecondary),
                      ),
                      if (rating != null) Stars(rating: rating),
                      if (entry.rewatch)
                        Container(
                          padding: const EdgeInsets.symmetric(
                            horizontal: SolarisSpacing.s2,
                          ),
                          decoration: BoxDecoration(
                            color: palette.surface2,
                            borderRadius: BorderRadius.circular(
                              SolarisRadius.xs,
                            ),
                          ),
                          child: Text('Rewatch', style: text.labelSmall),
                        ),
                    ],
                  ),
                  if (review != null) ...[
                    const SizedBox(height: SolarisSpacing.s2),
                    ReviewText(id: id, review: review, own: own),
                  ],
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// The watchlist: films the owner wants to watch, most recently added first (FR-07.5). The
/// owner takes a film off it here (FR-08.6, M-DIARY-05 Remove); films are added on the film page.
class WatchlistTab extends StatefulWidget {
  const WatchlistTab({
    super.key,
    required this.screen,
    required this.username,
    this.own = false,
  });

  final String screen;
  final String username;
  final bool own;

  @override
  State<WatchlistTab> createState() => _WatchlistTabState();
}

class _WatchlistTabState extends State<WatchlistTab> {
  /// Bumped after a film is removed, so the watchlist is read again.
  var _version = 0;

  Future<void> _remove(ProfileFilmCard film) async {
    final api = AppScope.of(context).api.profile;
    try {
      await api.removeFromWatchlist(filmId: film.id);
      if (!mounted) return;
      showToast(context, 'Removed from your watchlist');
      setState(() => _version += 1);
    } catch (error) {
      if (!mounted) return;
      showToast(
        context,
        failureText(error, "Couldn't change your watchlist. Try again."),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final api = AppScope.of(context).api.profile;
    final screen = widget.screen;
    final username = widget.username;
    return PagedSection<ProfileFilmCard>(
      key: ValueKey(_version),
      screen: screen,
      hiddenText: '$username keeps this section private.',
      fetch: (page) async {
        final answer = await api.watchlist(username: username, page: page);
        return PageOf(answer.films, hasMore: answer.hasMore);
      },
      empty: const EmptyState(title: 'Add films you want to watch'),
      builder: (context, items) => PosterGrid(
        count: items.length,
        tile: (context, index, width) {
          final film = items[index];
          return TestId(
            '$screen.watchlist-${film.id}',
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                FilmLink(
                  film: film,
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      ProfilePoster(film: film, width: width),
                      FilmCaption(film: film),
                    ],
                  ),
                ),
                if (widget.own)
                  TestId(
                    '$screen.watchlist-${film.id}.remove',
                    child: Semantics(
                      label: 'Remove from watchlist: ${film.title}',
                      button: true,
                      excludeSemantics: true,
                      child: TextButton(
                        onPressed: () => _remove(film),
                        child: const Text('Remove'),
                      ),
                    ),
                  ),
              ],
            ),
          );
        },
      ),
    );
  }
}

/// The owner's lists, newest first, each with its first posters (FR-07.7). A list opens its
/// page; the owner also makes new ones. The tab is read again when a list page closes.
class ListsTab extends StatefulWidget {
  const ListsTab({
    super.key,
    required this.screen,
    required this.username,
    required this.own,
  });

  final String screen;
  final String username;
  final bool own;

  @override
  State<ListsTab> createState() => _ListsTabState();
}

class _ListsTabState extends State<ListsTab> {
  /// Bumped after a list page closes, so the lists are read again.
  var _version = 0;

  Future<void> _open(String id) async {
    await context.push(Routes.list(id));
    if (mounted) setState(() => _version += 1);
  }

  Future<void> _create() async {
    final api = AppScope.of(context).api.profile;
    String? created;
    final saved = await editListTexts(
      context,
      heading: 'New list',
      save: (texts) async => created = (await api.createList(body: texts)).id,
    );
    final id = created;
    if (saved && id != null && mounted) await _open(id);
  }

  @override
  Widget build(BuildContext context) {
    final api = AppScope.of(context).api.profile;
    final screen = widget.screen;
    final username = widget.username;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (widget.own)
          Align(
            alignment: Alignment.centerLeft,
            child: TestId(
              '$screen.new-list',
              child: FilledButton.icon(
                onPressed: _create,
                icon: const Icon(Icons.add),
                label: const Text('New list'),
              ),
            ),
          ),
        PagedSection<ListSummaryDto>(
          key: ValueKey(_version),
          screen: screen,
          hiddenText: '$username keeps this section private.',
          fetch: (page) async {
            final answer = await api.lists(username: username, page: page);
            return PageOf(answer.lists, hasMore: answer.hasMore);
          },
          empty: const EmptyState(
            title: 'No lists yet',
            text: 'Make lists for any mood, theme or friend.',
          ),
          builder: (context, items) => Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              for (final summary in items)
                _ListCard(
                  screen: screen,
                  summary: summary,
                  onTap: () => _open(summary.id),
                ),
            ],
          ),
        ),
      ],
    );
  }
}

class _ListCard extends StatelessWidget {
  const _ListCard({
    required this.screen,
    required this.summary,
    required this.onTap,
  });

  final String screen;
  final ListSummaryDto summary;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    final description = summary.description;
    final count = summary.filmCount;
    return TestId(
      '$screen.list-${summary.id}',
      child: Card(
        margin: const EdgeInsets.only(bottom: SolarisSpacing.s3),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: onTap,
          child: Semantics(
            button: true,
            child: Padding(
              padding: const EdgeInsets.all(SolarisSpacing.s3),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  if (summary.preview.isNotEmpty)
                    ExcludeSemantics(
                      child: LayoutBuilder(
                        builder: (context, constraints) {
                          const gap = SolarisSpacing.s2;
                          final width = (constraints.maxWidth - gap * 3) / 4;
                          return Row(
                            children: [
                              for (final (n, film)
                                  in summary.preview.take(4).indexed) ...[
                                if (n > 0) const SizedBox(width: gap),
                                ProfilePoster(film: film, width: width),
                              ],
                            ],
                          );
                        },
                      ),
                    ),
                  const SizedBox(height: SolarisSpacing.s2),
                  Text(summary.title, style: text.titleSmall),
                  if (description != null && description.isNotEmpty)
                    Text(
                      description,
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(color: palette.textSecondary),
                    ),
                  Text(
                    count == 1 ? '1 film' : '$count films',
                    style: TextStyle(color: palette.textSecondary),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
