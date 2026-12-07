import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../api/generated/catalog/models/film_card_dto.dart';
import '../../api/generated/screenings/models/screening_user.dart';
import '../../app/app_scope.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// The clock the screens read; tests set a fixed one.
DateTime Function() screeningsClock = DateTime.now;

/// The message to show for a failed call: the API's own sentence (written for users).
String messageOf(Object error) {
  if (error is DioException) {
    final failure = ApiError.from(error);
    return failure.code == 'rate_limited'
        ? 'Too many changes. Try again in a minute.'
        : failure.message;
  }
  return 'Something went wrong. Try again.';
}

/// Whether a failed call means the thing is hidden or gone ("not found", FR-02.5).
bool isNotFound(Object error) =>
    error is DioException && error.response?.statusCode == 404;

const _weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
const _months = [
  'Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', //
  'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec',
];

/// A date and time in the device's time zone, e.g. "Fri 4 Dec, 21:00" (NFR-34).
String when(DateTime instant) {
  final local = instant.toLocal();
  String two(int n) => n.toString().padLeft(2, '0');
  return '${_weekdays[local.weekday - 1]} ${local.day} ${_months[local.month - 1]}, '
      '${two(local.hour)}:${two(local.minute)}';
}

/// The time until [instant] in the two largest units ("4 d 2 h", "2 h", "35 min"); `null`
/// once it has passed.
String? timeLeft(DateTime instant, DateTime now) {
  final left = instant.difference(now);
  if (left <= Duration.zero) return null;
  if (left.inMinutes < 1) return '${left.inSeconds + 1} s';
  final days = left.inDays;
  final hours = left.inHours % 24;
  final minutes = left.inMinutes % 60;
  if (days > 0) return hours > 0 ? '$days d $hours h' : '$days d';
  if (left.inHours > 0) {
    return minutes > 0 ? '${left.inHours} h $minutes min' : '${left.inHours} h';
  }
  return '$minutes min';
}

/// "2014 · 196 min", leaving out what is unknown.
String filmFacts(int? year, int? minutes) => [
  if (year != null) '$year',
  if (minutes != null) '$minutes min',
].join(' · ');

/// Opens an external page (ticket, festival, platform) outside the app.
Future<void> openLink(BuildContext context, String url) async {
  final uri = Uri.tryParse(url);
  final opened =
      uri != null && await launchUrl(uri, mode: LaunchMode.externalApplication);
  if (!opened && context.mounted) {
    ScaffoldMessenger.of(context)
        .showSnackBar(const SnackBar(content: Text("Couldn't open the link.")));
  }
}

/// A username with the blue tick of a verified user (FR-03.4).
class UserChip extends StatelessWidget {
  const UserChip(this.user, {super.key});

  final ScreeningUser user;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Chip(
      label: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(user.username),
          if (user.verified) ...[
            const SizedBox(width: SolarisSpacing.s1),
            Icon(
              Icons.verified,
              size: 16,
              color: palette.verifiedTick,
              semanticLabel: 'Verified',
            ),
          ],
        ],
      ),
    );
  }
}

/// A film poster from TMDB's image CDN (never stored by us, NFR-29), or a block with the title.
class Poster extends StatelessWidget {
  const Poster({
    super.key,
    required this.title,
    required this.path,
    this.width = SolarisSize.posterSWidth,
  });

  final String title;
  final String? path;
  final double width;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final fallback = Container(
      color: palette.surface2,
      alignment: Alignment.center,
      padding: const EdgeInsets.all(SolarisSpacing.s1),
      child: Text(
        title,
        textAlign: TextAlign.center,
        style: Theme.of(context).textTheme.labelSmall,
      ),
    );
    return ClipRRect(
      borderRadius: BorderRadius.circular(SolarisRadius.poster),
      child: SizedBox(
        width: width,
        height: width / SolarisSize.posterRatio,
        child: path == null
            ? fallback
            : Image.network(
                'https://image.tmdb.org/t/p/w185$path',
                fit: BoxFit.cover,
                semanticLabel: '$title poster',
                errorBuilder: (context, error, stack) => fallback,
              ),
      ),
    );
  }
}

/// A red line for a refused action.
class ErrorText extends StatelessWidget {
  const ErrorText(this.message, {super.key});

  final String? message;

  @override
  Widget build(BuildContext context) {
    final text = message;
    if (text == null) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
      child: Text(text, style: TextStyle(color: context.palette.dangerText)),
    );
  }
}

/// Asks to confirm a destructive step; `true` when confirmed.
Future<bool> confirm(
  BuildContext context, {
  required String id,
  required String title,
  required String text,
  required String action,
}) async {
  final answer = await showDialog<bool>(
    context: context,
    builder: (context) => TestId(
      id,
      child: AlertDialog(
        title: Text(title),
        content: Text(text),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: const Text('Keep it'),
          ),
          TestId(
            '$id.confirm',
            child: FilledButton(
              onPressed: () => Navigator.of(context).pop(true),
              child: Text(action),
            ),
          ),
        ],
      ),
    ),
  );
  return answer ?? false;
}

/// Searches the catalogue (T-05) in a bottom sheet and returns the chosen film.
Future<FilmCardDto?> pickFilm(BuildContext context, {required String id}) =>
    showModalBottomSheet<FilmCardDto>(
      context: context,
      isScrollControlled: true,
      builder: (context) => _FilmSearchSheet(id: id),
    );

class _FilmSearchSheet extends StatefulWidget {
  const _FilmSearchSheet({required this.id});

  final String id;

  @override
  State<_FilmSearchSheet> createState() => _FilmSearchSheetState();
}

class _FilmSearchSheetState extends State<_FilmSearchSheet> {
  final _query = TextEditingController();
  List<FilmCardDto>? _results;
  String? _error;

  @override
  void dispose() {
    _query.dispose();
    super.dispose();
  }

  Future<void> _search() async {
    final text = _query.text.trim();
    if (text.isEmpty) return;
    try {
      final page = await AppScope.of(context).api.catalog.searchFilms(q: text);
      if (mounted) {
        setState(() {
          _results = page.films;
          _error = null;
        });
      }
    } catch (error) {
      if (mounted) setState(() => _error = messageOf(error));
    }
  }

  @override
  Widget build(BuildContext context) {
    final results = _results;
    return TestId(
      widget.id,
      child: Padding(
        padding: EdgeInsets.only(
          left: SolarisSpacing.s4,
          right: SolarisSpacing.s4,
          top: SolarisSpacing.s4,
          bottom: MediaQuery.viewInsetsOf(context).bottom + SolarisSpacing.s4,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            TestId(
              '${widget.id}.query',
              child: TextField(
                controller: _query,
                autofocus: true,
                maxLength: 100,
                textInputAction: TextInputAction.search,
                decoration: const InputDecoration(labelText: 'Search films'),
                onSubmitted: (_) => _search(),
              ),
            ),
            TestId(
              '${widget.id}.search',
              child: FilledButton(
                onPressed: _search,
                child: const Text('Search'),
              ),
            ),
            ErrorText(_error),
            if (results != null && results.isEmpty)
              const Text('No films found.'),
            if (results != null)
              Flexible(
                child: ListView(
                  shrinkWrap: true,
                  children: [
                    for (final film in results)
                      TestId(
                        '${widget.id}.result-${film.id}',
                        child: ListTile(
                          leading: Poster(
                            title: film.title,
                            path: film.posterPath,
                            width: SolarisSpacing.s8,
                          ),
                          title: Text(film.title),
                          subtitle: Text(filmFacts(film.releaseYear, null)),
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
