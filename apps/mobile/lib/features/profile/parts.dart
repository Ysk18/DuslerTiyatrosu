import 'dart:math' as math;
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/profile/models/list_summary_dto.dart';
import '../../api/generated/profile/models/profile_film_card.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';

/// Leaves a pushed screen with [result]; a screen opened as the first page (a link) goes to
/// [fallback] instead.
void leaveScreen<T>(
  BuildContext context, {
  T? result,
  String fallback = Paths.profile,
}) {
  final navigator = Navigator.of(context);
  if (navigator.canPop()) {
    navigator.pop(result);
  } else {
    GoRouter.maybeOf(context)?.go(fallback);
  }
}

/// A hidden or missing resource (`404`): the one "not found" design (C-NOT-FOUND, M-SYSTEM-01)
/// and nothing of the resource. The screen keeps its own id on the root, so the router still
/// knows which screen answered; the content carries M-SYSTEM-01.
class HiddenScreen extends StatelessWidget {
  const HiddenScreen({super.key, required this.id});

  final String id;

  void _back(BuildContext context) =>
      leaveScreen<void>(context, fallback: Paths.home);

  @override
  Widget build(BuildContext context) => SolarisScaffold(
    id: id,
    appBar: SolarisAppBar(
      leading: AppBarLeading.back,
      onBack: () => _back(context),
    ),
    scrollable: false,
    body: SafeArea(
      top: false,
      child: NotFound(
        id: ScreenIds.notFound,
        onBack: () => _back(context),
        onHome: () => GoRouter.maybeOf(context)?.go(Paths.home),
      ),
    ),
  );
}

/// A screen while its first read runs.
class LoadingScreen extends StatelessWidget {
  const LoadingScreen({super.key, required this.id, this.title});

  final String id;
  final String? title;

  @override
  Widget build(BuildContext context) => SolarisScaffold(
    id: id,
    appBar: SolarisAppBar(title: title),
    body: Column(
      children: [
        for (var i = 0; i < 5; i++) ...[
          const Skeleton.row(),
          const SizedBox(height: SolarisSpacing.s3),
        ],
      ],
    ),
  );
}

/// A screen whose first read failed: "The reel slipped" with Try again.
class FailedScreen extends StatelessWidget {
  const FailedScreen({
    super.key,
    required this.id,
    required this.onRetry,
    this.title,
  });

  final String id;
  final VoidCallback onRetry;
  final String? title;

  @override
  Widget build(BuildContext context) => SolarisScaffold(
    id: id,
    appBar: SolarisAppBar(title: title),
    scrollable: false,
    body: ErrorState(id: '$id.error-state', onRetry: onRetry),
  );
}

/// A section's display title with something at its end ("WATCHLIST · Newest first · See all").
class SectionTitle extends StatelessWidget {
  const SectionTitle({super.key, this.id, required this.title, this.trailing});

  final String? id;
  final String title;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) => withTestId(
    id,
    ConstrainedBox(
      constraints: const BoxConstraints(minHeight: SolarisSize.touchMin - 8),
      child: Row(
        children: [
          Expanded(
            child: Semantics(
              header: true,
              child: DisplayText(
                title,
                style: context.type.displayS.copyWith(fontSize: 20),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
            ),
          ),
          if (trailing != null) ...[
            const SizedBox(width: SolarisSpacing.s2),
            trailing!,
          ],
        ],
      ),
    ),
  );
}

/// A quiet text link ("See all"), 48 dp tall.
class QuietLink extends StatelessWidget {
  const QuietLink({
    super.key,
    this.id,
    required this.label,
    required this.onTap,
    this.semanticLabel,
  });

  final String? id;
  final String label;
  final VoidCallback onTap;
  final String? semanticLabel;

  @override
  Widget build(BuildContext context) => withTestId(
    id,
    Semantics(
      button: true,
      label: semanticLabel ?? label,
      excludeSemantics: true,
      onTap: onTap,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(SolarisRadius.s),
        child: ConstrainedBox(
          constraints: const BoxConstraints(
            minHeight: SolarisSize.touchMin,
            minWidth: SolarisSize.touchMin,
          ),
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s1),
            child: Center(
              widthFactor: 1,
              child: Text(
                label,
                style: context.type.labelM.copyWith(
                  color: context.colors.textSecondary,
                  fontWeight: FontWeight.w400,
                ),
              ),
            ),
          ),
        ),
      ),
    ),
  );
}

/// A list's three-poster collage (M-LISTS-02).
class ListCollage extends StatelessWidget {
  const ListCollage({super.key, required this.films});

  final List<ProfileFilmCard> films;

  @override
  Widget build(BuildContext context) {
    ProfileFilmCard? at(int i) => i < films.length ? films[i] : null;
    return SizedBox(
      width: 72,
      height: 56,
      child: Stack(
        children: [
          Positioned(
            left: 0,
            top: 4,
            child: PosterImage(
              posterUrl: tmdbImage(at(2)?.posterPath, size: TmdbSize.w185),
              width: 34,
            ),
          ),
          Positioned(
            left: 14,
            top: 2,
            child: PosterImage(
              posterUrl: tmdbImage(at(1)?.posterPath, size: TmdbSize.w185),
              width: 35,
            ),
          ),
          Positioned(
            left: 30,
            top: 0,
            child: PosterImage(
              posterUrl: tmdbImage(at(0)?.posterPath, size: TmdbSize.w185),
              width: 37,
            ),
          ),
        ],
      ),
    );
  }
}

/// One list in a cinema or the lists screen: collage, title, count; opens the list.
class ListRow extends StatelessWidget {
  const ListRow({super.key, required this.id, required this.list});

  final String id;
  final ListSummaryDto list;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return AppLink(
      id: id,
      path: Paths.list(list.id),
      label: '${list.title}, ${countOf(list.filmCount, 'film')}',
      child: Container(
        constraints: const BoxConstraints(minHeight: 68),
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
        decoration: BoxDecoration(
          border: Border(bottom: BorderSide(color: colors.surface2)),
        ),
        child: Row(
          children: [
            ListCollage(films: list.preview),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    list.title,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: type.titleM.copyWith(fontSize: 15),
                  ),
                  Text(
                    countOf(list.filmCount, 'film'),
                    style: type.labelM.copyWith(
                      color: colors.textSecondary,
                      fontWeight: FontWeight.w400,
                    ),
                  ),
                ],
              ),
            ),
            Icon(Symbols.chevron_right_rounded, color: colors.textSecondary),
          ],
        ),
      ),
    );
  }
}

/// "Coming soon · 12 Dec" (+ " · Worldwide date") under an unreleased watchlist film on the
/// cinema's shelf (BG-PROF-04, UI-161; copy.md M-PROFILE-02).
class ComingSoonLabel extends StatelessWidget {
  const ComingSoonLabel({super.key, this.id, required this.soon});

  final String? id;
  final ComingSoon soon;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final text =
        'Coming soon · ${soon.short}${soon.worldwide ? ' · Worldwide date' : ''}';
    return withTestId(
      id,
      Container(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
        decoration: BoxDecoration(
          color: colors.warningContainer,
          borderRadius: BorderRadius.circular(SolarisRadius.xs),
        ),
        child: Text(
          text,
          maxLines: 3,
          overflow: TextOverflow.ellipsis,
          style: context.type.labelM.copyWith(
            color: colors.warningText,
            fontSize: 11,
            height: 1.25,
          ),
        ),
      ),
    );
  }
}

/// A row of the Diary / Watchlist card of a cinema: icon, label, detail and a chevron.
class EntryRow extends StatelessWidget {
  const EntryRow({
    super.key,
    required this.id,
    required this.icon,
    required this.label,
    this.detail,
    required this.onTap,
    this.divider = false,
  });

  final String id;
  final IconData icon;
  final String label;
  final String? detail;
  final VoidCallback onTap;
  final bool divider;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return withTestId(
      id,
      Semantics(
        button: true,
        label: detail == null ? label : '$label, $detail',
        excludeSemantics: true,
        onTap: onTap,
        child: InkWell(
          onTap: onTap,
          child: Container(
            constraints: const BoxConstraints(minHeight: 56),
            padding: const EdgeInsets.fromLTRB(
              SolarisSpacing.s4,
              SolarisSpacing.s2,
              SolarisSpacing.s2,
              SolarisSpacing.s2,
            ),
            decoration: BoxDecoration(
              border: divider
                  ? Border(top: BorderSide(color: colors.surface0))
                  : null,
            ),
            child: Row(
              children: [
                Icon(icon, size: 22, color: colors.textSecondary),
                const SizedBox(width: SolarisSpacing.s4),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Text(
                        label,
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: type.titleM.copyWith(fontSize: 15),
                      ),
                      if (detail != null)
                        Text(
                          detail!,
                          style: type.labelM.copyWith(
                            color: colors.textSecondary,
                            fontWeight: FontWeight.w400,
                          ),
                        ),
                    ],
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Icon(
                  Symbols.chevron_right_rounded,
                  color: colors.textSecondary,
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// The velvet-curtain default photo under a spotlight (M-PROFILE-02.first-time).
class _CurtainPainter extends CustomPainter {
  const _CurtainPainter({
    required this.deep,
    required this.fold,
    required this.light,
    required this.spot,
  });

  final Color deep;
  final Color fold;
  final Color light;
  final Color spot;

  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawRect(Offset.zero & size, Paint()..color = deep);
    final stripe = size.width / 24;
    for (var x = 0.0; x < size.width; x += stripe * 2) {
      canvas.drawRect(
        Rect.fromLTWH(x + stripe * 0.4, 0, stripe, size.height),
        Paint()..color = fold,
      );
      canvas.drawRect(
        Rect.fromLTWH(x + stripe * 1.1, 0, stripe * 0.35, size.height),
        Paint()..color = light,
      );
    }
    canvas.drawCircle(
      Offset(size.width / 2, size.height * 0.28),
      size.width * 0.52,
      Paint()
        ..shader = RadialGradient(colors: [spot, spot.withValues(alpha: 0)])
            .createShader(
              Rect.fromCircle(
                center: Offset(size.width / 2, size.height * 0.28),
                radius: size.width * 0.52,
              ),
            ),
    );
  }

  @override
  bool shouldRepaint(_CurtainPainter old) => false;
}

/// A cinema's round photo (FR-07.4). The photo follows the profile's privacy level, so it is
/// fetched with the session's token through the API client at `?v=<photo_version>`. Without a
/// photo the owner sees the velvet curtain and everyone else the initials. [bytes] shows a
/// photo that is not saved yet (a crop on its way up).
class ProfilePhoto extends StatefulWidget {
  const ProfilePhoto({
    super.key,
    this.id,
    required this.username,
    required this.name,
    required this.version,
    this.size = 88,
    this.owner = false,
    this.bytes,
    this.ring,
  });

  final String? id;
  final String username;
  final String name;
  final String? version;
  final double size;
  final bool owner;
  final Uint8List? bytes;
  final Color? ring;

  @override
  State<ProfilePhoto> createState() => _ProfilePhotoState();
}

class _ProfilePhotoState extends State<ProfilePhoto> {
  Uint8List? _bytes;
  String? _loaded;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _fetch();
  }

  @override
  void didUpdateWidget(ProfilePhoto old) {
    super.didUpdateWidget(old);
    if (old.version != widget.version || old.username != widget.username) {
      _fetch();
    }
  }

  void _fetch() {
    final version = widget.version;
    if (version == null) {
      _loaded = null;
      _bytes = null;
      return;
    }
    if (version == _loaded) return;
    _loaded = version;
    final scope = AppScope.maybeOf(context);
    if (scope == null) return;
    scope.api.profile
        .photo(username: widget.username, v: version)
        .then((data) {
          if (mounted && _loaded == version) {
            setState(() => _bytes = Uint8List.fromList(data));
          }
        })
        .catchError((Object _) {
          // A photo that can't be read looks like no photo.
          if (mounted && _loaded == version) setState(() => _bytes = null);
        });
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final shown = widget.bytes ?? (widget.version == null ? null : _bytes);
    final Widget fallback = widget.owner
        ? CustomPaint(
            size: Size.square(widget.size),
            painter: _CurtainPainter(
              deep: colors.dangerContainer,
              fold: colors.accentFill,
              light: colors.accentText.withValues(alpha: 0.35),
              spot: colors.warningText.withValues(alpha: 0.42),
            ),
          )
        : Avatar(name: widget.name, size: widget.size);
    final photo = ClipOval(
      child: SizedBox.square(
        dimension: widget.size,
        child: shown == null
            ? fallback
            : Image.memory(
                shown,
                fit: BoxFit.cover,
                gaplessPlayback: true,
                errorBuilder: (_, _, _) => fallback,
              ),
      ),
    );
    return withTestId(
      widget.id,
      Semantics(
        image: true,
        label: shown == null
            ? '${widget.username} has no profile photo'
            : 'Profile photo of ${widget.username}',
        excludeSemantics: true,
        child: Container(
          padding: const EdgeInsets.all(5),
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            border: Border.all(
              color: widget.ring ?? colors.outlineStrong,
              width: 2,
            ),
          ),
          child: photo,
        ),
      ),
    );
  }
}

/// A ring that turns while a photo goes up (M-PROFILE-02.uploading-in-edit-mode).
class UploadRing extends StatefulWidget {
  const UploadRing({super.key, required this.size});

  final double size;

  @override
  State<UploadRing> createState() => _UploadRingState();
}

class _UploadRingState extends State<UploadRing>
    with SingleTickerProviderStateMixin {
  late final AnimationController _spin = AnimationController(
    vsync: this,
    duration: const Duration(milliseconds: 1200),
  );

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (context.reduceMotion) {
      _spin.stop();
    } else if (!_spin.isAnimating) {
      _spin.repeat();
    }
  }

  @override
  void dispose() {
    _spin.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final color = context.colors.accentText;
    return Semantics(
      label: 'Uploading your photo',
      liveRegion: true,
      child: AnimatedBuilder(
        animation: _spin,
        builder: (context, _) => Transform.rotate(
          angle: _spin.value * 2 * math.pi,
          child: CustomPaint(
            size: Size.square(widget.size),
            painter: _ArcPainter(color),
          ),
        ),
      ),
    );
  }
}

class _ArcPainter extends CustomPainter {
  const _ArcPainter(this.color);

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawArc(
      (Offset.zero & size).deflate(1.5),
      -math.pi / 2,
      math.pi * 1.3,
      false,
      Paint()
        ..color = color
        ..style = PaintingStyle.stroke
        ..strokeCap = StrokeCap.round
        ..strokeWidth = 3,
    );
  }

  @override
  bool shouldRepaint(_ArcPainter old) => old.color != color;
}

/// A switch row ("Rewatch", "Contains spoilers"), 56 dp, the whole row toggles it.
class SwitchRow extends StatelessWidget {
  const SwitchRow({
    super.key,
    required this.id,
    required this.icon,
    required this.label,
    this.detail,
    required this.value,
    required this.onChanged,
    this.spoiler = false,
  });

  final String id;
  final IconData icon;
  final String label;
  final String? detail;
  final bool value;
  final ValueChanged<bool>? onChanged;

  /// The spoiler colours (`spoiler.*` tokens) when on.
  final bool spoiler;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final onColor = spoiler ? colors.spoilerVeil : colors.accentFill;
    return withTestId(
      id,
      Semantics(
        toggled: value,
        label: label,
        hint: detail,
        excludeSemantics: true,
        onTap: onChanged == null ? null : () => onChanged!(!value),
        child: InkWell(
          onTap: onChanged == null ? null : () => onChanged!(!value),
          borderRadius: BorderRadius.circular(SolarisRadius.m),
          child: ConstrainedBox(
            constraints: const BoxConstraints(minHeight: 56),
            child: Row(
              children: [
                Icon(
                  icon,
                  size: 22,
                  color: spoiler && value
                      ? colors.spoilerText
                      : colors.textSecondary,
                ),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Text(label, style: type.bodyL.copyWith(fontSize: 15)),
                      if (detail != null)
                        Text(
                          detail!,
                          style: type.labelM.copyWith(
                            color: colors.textSecondary,
                            fontWeight: FontWeight.w400,
                          ),
                        ),
                    ],
                  ),
                ),
                ExcludeSemantics(
                  child: Switch(
                    value: value,
                    onChanged: onChanged,
                    activeTrackColor: onColor,
                    activeThumbColor: colors.textPrimary,
                    inactiveTrackColor: colors.surface3,
                    inactiveThumbColor: colors.textPrimary,
                    trackOutlineColor: WidgetStatePropertyAll(
                      colors.outlineSubtle,
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// A banner inside a form ("Couldn't save. Your log is still here.").
class FormBanner extends StatelessWidget {
  const FormBanner({super.key, this.id, required this.text});

  final String? id;
  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      id,
      Semantics(
        liveRegion: true,
        child: Container(
          padding: const EdgeInsets.symmetric(
            horizontal: SolarisSpacing.s3 + 2,
            vertical: SolarisSpacing.s3,
          ),
          decoration: BoxDecoration(
            color: colors.dangerContainer,
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            border: Border.all(color: colors.dangerText.withValues(alpha: 0.4)),
          ),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Icon(
                Symbols.cloud_off_rounded,
                size: 20,
                color: colors.dangerText,
              ),
              const SizedBox(width: SolarisSpacing.s2 + 2),
              Expanded(
                child: Text(
                  text,
                  style: context.type.bodyM.copyWith(color: colors.textPrimary),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// A small icon button with a label for screen readers, 48 dp.
class IconAction extends StatelessWidget {
  const IconAction({
    super.key,
    this.id,
    required this.icon,
    required this.label,
    required this.onPressed,
    this.color,
    this.selected = false,
    this.size = 20,
  });

  final String? id;
  final IconData icon;
  final String label;
  final VoidCallback? onPressed;
  final Color? color;
  final bool selected;
  final double size;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      id,
      Semantics(
        button: true,
        label: label,
        enabled: onPressed != null,
        excludeSemantics: true,
        onTap: onPressed,
        child: SizedBox.square(
          dimension: SolarisSize.touchMin,
          child: Material(
            color: selected ? colors.accentContainer : Colors.transparent,
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            child: InkWell(
              borderRadius: BorderRadius.circular(SolarisRadius.m),
              onTap: onPressed,
              child: Icon(
                icon,
                size: size,
                fill: selected ? 1 : 0,
                color: onPressed == null
                    ? colors.outlineStrong
                    : color ??
                          (selected ? colors.accentText : colors.textSecondary),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Tiles in [columns] equal columns whose height follows their content (a poster with its
/// caption and actions), unlike a grid with a fixed aspect ratio that cuts long titles.
class PosterGrid extends StatelessWidget {
  const PosterGrid({
    super.key,
    required this.columns,
    required this.children,
    this.spacing = SolarisSpacing.s3,
    this.runSpacing = SolarisSpacing.s4,
  });

  final int columns;
  final List<Widget> children;
  final double spacing;
  final double runSpacing;

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, constraints) {
      final width = ((constraints.maxWidth - spacing * (columns - 1)) / columns)
          .floorToDouble();
      return Wrap(
        spacing: spacing,
        runSpacing: runSpacing,
        children: [
          for (final child in children) SizedBox(width: width, child: child),
        ],
      );
    },
  );
}
