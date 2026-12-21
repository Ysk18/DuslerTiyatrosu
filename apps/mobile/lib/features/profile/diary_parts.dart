import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'parts.dart';

/// The longest review (FR-08.3), as on the server.
const reviewLimit = 5000;

/// The most diary pages read to find an entry by film, or by id while `GET /api/diary/{id}`
/// answers nothing (the contract placeholder).
const _scanPages = 10;

/// A diary entry with whose diary it is, handed from the diary to the entry and review screens.
class EntryArgs {
  const EntryArgs(this.entry, {required this.username});

  final DiaryEntryDto entry;
  final String username;
}

/// The entry [entryId] read on its own, with whose diary it is (BG-PROF-15): any entry the
/// viewer may see, mine or someone else's. A `404` is hidden or gone, or the contract
/// placeholder: then my own newest diary pages are searched as before; `null` when it is not
/// there either.
Future<EntryArgs?> readEntry(SolarisApi api, String me, String entryId) async {
  try {
    final view = await api.profile.entryView(entryId: entryId);
    return EntryArgs(view.entry, username: view.username);
  } on DioException catch (error) {
    if (ApiError.from(error).status != 404) rethrow;
  }
  final found = await findEntry(api, me, entryId: entryId);
  return found == null ? null : EntryArgs(found, username: me);
}

/// Finds one of [username]'s entries by [entryId], or the newest entry of [filmId], in the
/// newest pages of the diary; `null` when it is not there.
Future<DiaryEntryDto?> findEntry(
  SolarisApi api,
  String username, {
  String? entryId,
  int? filmId,
}) async {
  for (var page = 1; page <= _scanPages; page++) {
    final answer = await api.profile.diary(username: username, page: page);
    for (final entry in answer.entries) {
      if (entry.id == entryId || entry.film.id == filmId) return entry;
    }
    if (!answer.hasMore) break;
  }
  return null;
}

/// Asks "Delete this entry?" (M-DIARY-04.delete-confirmation), deletes it and says "Entry
/// deleted" with Undo (M-DIARY-04.deleted-undo). The API deletes the entry with its review and
/// keeps the current rating of the film (UI-142); Undo restores the same entry, with its id and
/// review, within ten minutes (`POST /api/diary/{id}/restore`, BG-PROF-14, UI-071). Logging the
/// film again would be a new entry, so it is never used for this. [changed] runs after the
/// delete and after a restore.
Future<bool> deleteEntry(
  BuildContext context, {
  required String id,
  required DiaryEntryDto entry,
  required Future<void> Function() changed,
}) async {
  final watched = longDate(parseDay(entry.watchedOn));
  final confirmed = await showConfirmation(
    context,
    id: id,
    title: 'Delete this entry?',
    text:
        '${entry.film.title}, watched $watched, and its review will be deleted. '
        'Your current rating for this film stays.',
    confirmLabel: 'Delete entry',
  );
  if (!confirmed || !context.mounted) return false;
  final api = AppScope.of(context).api;
  // The toast outlives an entry screen that closes after the delete.
  final root = Navigator.of(context, rootNavigator: true).context;
  try {
    await api.profile.deleteEntry(entryId: entry.id);
  } on DioException catch (error) {
    if (context.mounted) {
      showToast(context, ApiError.from(error).message, kind: ToastKind.error);
    }
    return false;
  }
  await changed();
  if (!context.mounted) return true;
  showToast(
    context,
    'Entry deleted',
    actionLabel: 'Undo',
    onAction: () =>
        unawaited(_restore(api, root, entryId: entry.id, changed: changed)),
  );
  return true;
}

Future<void> _restore(
  SolarisApi api,
  BuildContext root, {
  required String entryId,
  required Future<void> Function() changed,
}) async {
  try {
    await api.profile.restoreEntry(entryId: entryId);
  } on DioException catch (error) {
    if (!root.mounted) return;
    showToast(
      root,
      ApiError.from(error).status == 404
          ? "This entry can't be brought back now."
          : "Couldn't bring the entry back. Try again.",
      kind: ToastKind.error,
    );
    return;
  }
  await changed();
}

/// The small poster, title and year block at the top of the log, entry and review screens.
class FilmHeader extends StatelessWidget {
  const FilmHeader({
    super.key,
    required this.film,
    this.kicker,
    this.detail,
    this.trailing,
    this.posterWidth = 44,
  });

  final FilmRef film;
  final String? kicker;
  final String? detail;
  final Widget? trailing;
  final double posterWidth;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final line = [
      if (film.year != null) '${film.year}',
      ?film.director,
    ].join(' · ');
    return Row(
      children: [
        FilmLink(
          filmId: film.id,
          title: film.title,
          child: PosterImage(
            posterUrl: tmdbImage(film.toCard().posterPath, size: TmdbSize.w185),
            width: posterWidth,
          ),
        ),
        const SizedBox(width: SolarisSpacing.s3),
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              if (kicker != null)
                Text(
                  kicker!.toUpperCase(),
                  style: type.monoS.copyWith(
                    color: colors.accentText,
                    letterSpacing: 0.9,
                  ),
                ),
              DisplayText(
                film.title,
                style: type.displayS,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
              if (line.isNotEmpty || detail != null)
                Text(
                  detail ?? line,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: type.bodyM.copyWith(color: colors.textSecondary),
                ),
            ],
          ),
        ),
        if (trailing != null) ...[
          const SizedBox(width: SolarisSpacing.s2),
          trailing!,
        ],
      ],
    );
  }
}

/// The watch date as a chip that opens the date picker; no future day can be picked (FR-08.1).
class WatchDateChip extends StatelessWidget {
  const WatchDateChip({
    super.key,
    required this.id,
    required this.value,
    required this.onChanged,
  });

  final String id;
  final DateTime value;
  final ValueChanged<DateTime> onChanged;

  Future<void> _pick(BuildContext context) async {
    final last = today();
    final picked = await showSolarisDatePicker(
      context: context,
      initialDate: value.isAfter(last) ? last : value,
      firstDate: DateTime(1900),
      lastDate: last,
      helpText: 'Watched on',
    );
    if (picked != null) {
      onChanged(DateTime(picked.year, picked.month, picked.day));
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final label = watchDate(value);
    return withTestId(
      id,
      Semantics(
        button: true,
        label: 'Watched: $label. Change the date',
        excludeSemantics: true,
        onTap: () => unawaited(_pick(context)),
        child: Material(
          color: colors.surface1,
          shape: StadiumBorder(side: BorderSide(color: colors.outlineSubtle)),
          child: InkWell(
            customBorder: const StadiumBorder(),
            onTap: () => unawaited(_pick(context)),
            child: ConstrainedBox(
              constraints: const BoxConstraints(
                minHeight: SolarisSize.touchMin,
              ),
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s4,
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(
                      Symbols.calendar_today_rounded,
                      size: 18,
                      color: colors.textPrimary,
                    ),
                    const SizedBox(width: SolarisSpacing.s2),
                    Text(label, style: context.type.labelL),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// The large star input with its explanation and a Clear button (`<id>.clear`).
class StarsField extends StatelessWidget {
  const StarsField({
    super.key,
    required this.id,
    required this.value,
    required this.onChanged,
  });

  final String id;
  final double? value;
  final ValueChanged<double?> onChanged;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final rating = value;
    return Column(
      children: [
        RatingInput(
          id: id,
          value: rating,
          size: RatingInputSize.large,
          showValue: false,
          onChanged: onChanged,
        ),
        const SizedBox(height: SolarisSpacing.s1),
        Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Flexible(
              child: Text(
                rating == null
                    ? 'Tap a star. Tap it again for a half.'
                    : '${stars(rating)} stars · helps your matches and '
                          'recommendations',
                textAlign: TextAlign.center,
                style: type.bodyM.copyWith(color: colors.textSecondary),
              ),
            ),
            if (rating != null)
              QuietLink(
                id: '$id.clear',
                label: 'Clear',
                semanticLabel: 'Clear the rating',
                onTap: () => onChanged(null),
              ),
          ],
        ),
      ],
    );
  }
}
