import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'brand.dart';
import 'ids.dart';

/// What sits at the start of C-APP-BAR.
enum AppBarLeading {
  /// A tab root: the title (or the wordmark) starts the bar.
  none,

  /// A pushed screen: Back, same as the system back.
  back,

  /// A form or a full-screen sheet: Close.
  close,
}

/// One icon action of C-APP-BAR: 48×48, a 24 dp icon, labelled for screen readers.
class AppBarAction extends StatelessWidget {
  const AppBarAction({
    super.key,
    this.id,
    required this.icon,
    required this.label,
    required this.onPressed,
    this.color,
    this.backgroundColor,
  });

  final String? id;
  final IconData icon;
  final String label;
  final VoidCallback? onPressed;
  final Color? color;

  /// A round fill behind the icon (Back over a backdrop, M-FILM-01).
  final Color? backgroundColor;

  @override
  Widget build(BuildContext context) => withTestId(
    id,
    IconButton(
      tooltip: label,
      onPressed: onPressed,
      iconSize: 24,
      style: backgroundColor == null
          ? null
          : IconButton.styleFrom(backgroundColor: backgroundColor),
      constraints: const BoxConstraints.tightFor(
        width: SolarisSize.touchMin,
        height: SolarisSize.touchMin,
      ),
      icon: Icon(icon, color: color ?? context.colors.textPrimary),
    ),
  );
}

/// C-APP-BAR: the top bar of every screen. 56 dp high.
///
/// Tab roots show the [title] (or the SOLARIS wordmark with [brand]) and the bell (put the
/// shell's `NotificationsBell` in [actions]); pushed screens show Back, the title and at most
/// two actions; forms show Close and their primary action ([trailing], e.g. a text button
/// "Save"). [scrolled] gives the bar `surface.1` (set it when the content scrolled under it);
/// [transparent] lays it over a backdrop, with Back on a round dark fill, until [scrolled]. [subtitle] is the quiet line under the title (a room's
/// "Slow Cinema Club · Fri 21:00"); [titleWidget] replaces the title (a chat's avatar and name).
/// Back is labelled "Back" and runs [onBack], or pops the route (the system back does the same).
class SolarisAppBar extends StatelessWidget implements PreferredSizeWidget {
  const SolarisAppBar({
    super.key,
    this.id,
    this.title,
    this.titleWidget,
    this.subtitle,
    this.brand = false,
    this.leading,
    this.onBack,
    this.actions = const [],
    this.trailing,
    this.scrolled = false,
    this.transparent = false,
  });

  /// The bar's test id; Back and Close are `<id>.back` / `<id>.close`. Use the screen id.
  final String? id;
  final String? title;
  final Widget? titleWidget;
  final String? subtitle;

  /// The SOLARIS wordmark instead of a title (Home).
  final bool brand;

  /// Defaults to [AppBarLeading.back] when the route can pop, otherwise none.
  final AppBarLeading? leading;
  final VoidCallback? onBack;
  final List<Widget> actions;

  /// A text action at the end (a form's "Save").
  final Widget? trailing;
  final bool scrolled;
  final bool transparent;

  @override
  Size get preferredSize => const Size.fromHeight(SolarisSize.appBar);

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final leadingKind =
        leading ??
        (ModalRoute.of(context)?.impliesAppBarDismissal ?? false
            ? AppBarLeading.back
            : AppBarLeading.none);
    void back() {
      if (onBack != null) {
        onBack!();
      } else {
        Navigator.of(context).maybePop();
      }
    }

    final Widget? lead = switch (leadingKind) {
      AppBarLeading.none => null,
      AppBarLeading.back => AppBarAction(
        id: id == null ? null : '$id.back',
        icon: Symbols.arrow_back_rounded,
        label: 'Back',
        backgroundColor: transparent && !scrolled ? colors.scrimDefault : null,
        onPressed: back,
      ),
      AppBarLeading.close => AppBarAction(
        id: id == null ? null : '$id.close',
        icon: Symbols.close_rounded,
        label: 'Close',
        onPressed: back,
      ),
    };

    Widget? head;
    if (titleWidget != null) {
      head = titleWidget;
    } else if (brand) {
      head = Semantics(
        header: true,
        child: SolarisWordmark(style: type.displayM),
      );
    } else if (title != null) {
      head = Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Semantics(
            header: true,
            child: DisplayText(
              title!,
              style: type.displayS,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ),
          if (subtitle != null)
            Text(
              subtitle!,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: type.labelM.copyWith(
                color: colors.textSecondary,
                fontWeight: FontWeight.w400,
              ),
            ),
        ],
      );
    }

    final bar = Container(
      height: SolarisSize.appBar,
      padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s1),
      child: Row(
        children: [
          ?lead,
          Expanded(
            child: Padding(
              padding: EdgeInsets.only(
                left: lead == null ? SolarisSpacing.s3 : SolarisSpacing.s1,
              ),
              child: Align(
                alignment: Alignment.centerLeft,
                child: head ?? const SizedBox.shrink(),
              ),
            ),
          ),
          ...actions,
          if (trailing != null)
            Padding(
              padding: const EdgeInsets.only(right: SolarisSpacing.s1),
              child: trailing,
            ),
        ],
      ),
    );
    return withTestId(
      id == null ? null : '$id.app-bar',
      AnimatedContainer(
        duration: context.motion(SolarisMotion.fast),
        color: transparent && !scrolled
            ? Colors.transparent
            : scrolled
            ? colors.surface1
            : colors.surface0,
        child: SafeArea(bottom: false, child: bar),
      ),
    );
  }
}
