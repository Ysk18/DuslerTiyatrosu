import 'package:flutter/material.dart';

import '../app/connection.dart';
import '../theme/solaris_theme.dart';
import 'ids.dart';
import 'toast.dart';

/// The widest a screen's body gets (UI-067): the design draws phones only, so on a tablet the
/// body is a centred column of this width, while the app bar and the bottom navigation stay
/// full width.
const double contentMaxWidth = 600;

/// The frame of every screen: the screen id on the root, the app bar, the connection banner
/// right under it (UI-178), the body and an optional docked [bottomAction].
///
/// Forms (UI-180): the scaffold resizes above the keyboard, so [bottomAction] (the screen's one
/// primary button) stays above it, and the scrolling body keeps the focused field in view
/// (`SolarisTextField` asks for 96 dp of room below it). Dragging the content hides the keyboard.
///
/// [scrollable] wraps [body] in a scroll view with the standard 16 dp gutters ([padding]); pass
/// `false` for lists and other bodies that scroll themselves. [onRefresh] adds pull to refresh.
class SolarisScaffold extends StatelessWidget {
  const SolarisScaffold({
    super.key,
    required this.id,
    this.appBar,
    required this.body,
    this.bottomAction,
    this.bottomGutter = SolarisSpacing.s4,
    this.scrollable = true,
    this.padding = const EdgeInsets.fromLTRB(
      SolarisSpacing.s4,
      SolarisSpacing.s2,
      SolarisSpacing.s4,
      SolarisSpacing.s6,
    ),
    this.onRefresh,
    this.showConnection = true,
    this.offlineText,
    this.backOnlineText,
    this.floatingActionButton,
    this.scrollController,
    this.backgroundColor,
    this.extendBehindAppBar = false,
  });

  /// No side gutters, for screens with full-bleed rows ([Gutter] pads the rest).
  static const bleed = EdgeInsets.fromLTRB(
    0,
    SolarisSpacing.s2,
    0,
    SolarisSpacing.s6,
  );

  /// The screen id (`M-FILM-01`), on the root so tests and the acceptance suite find the screen.
  final String id;
  final PreferredSizeWidget? appBar;
  final Widget body;

  /// Docked at the bottom, above the keyboard (a form's primary button, a composer). A bottom
  /// toast stands above it ([ToastClearance]).
  final Widget? bottomAction;

  /// The side margin of [bottomAction]: the screen's 16 dp, or a form's own gutter so the
  /// button is as wide as the fields (the auth forms' 20 dp, RR-076).
  final double bottomGutter;
  final bool scrollable;
  final EdgeInsetsGeometry padding;
  final Future<void> Function()? onRefresh;

  /// The offline / reconnecting banner under the app bar.
  final bool showConnection;
  final String? offlineText;

  /// What came back, when the screen knows ("Back online · 3 new").
  final String? backOnlineText;
  final Widget? floatingActionButton;
  final ScrollController? scrollController;
  final Color? backgroundColor;

  /// Lays the body under the app bar, from the top edge (a backdrop under a transparent
  /// `SolarisAppBar`, M-FILM-01). The body then starts at 0: pad what must stay below the bar.
  final bool extendBehindAppBar;

  @override
  Widget build(BuildContext context) {
    Widget content = body;
    if (scrollable) {
      content = SingleChildScrollView(
        controller: scrollController,
        keyboardDismissBehavior: ScrollViewKeyboardDismissBehavior.onDrag,
        physics: onRefresh == null
            ? null
            : const AlwaysScrollableScrollPhysics(),
        padding: padding,
        child: body,
      );
    }
    if (onRefresh != null) {
      content = RefreshIndicator(onRefresh: onRefresh!, child: content);
    }
    final action = bottomAction;
    return withTestId(
      id,
      Scaffold(
        backgroundColor: backgroundColor,
        resizeToAvoidBottomInset: true,
        extendBodyBehindAppBar: extendBehindAppBar,
        appBar: appBar,
        floatingActionButton: floatingActionButton,
        // Left and right insets (a landscape camera cutout, UI-188) and the tablet width
        // (UI-067) apply to everything under the app bar.
        body: SafeArea(
          top: false,
          bottom: false,
          child: _ContentWidth(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                if (showConnection && !extendBehindAppBar)
                  ConnectionBanner(
                    offlineText: offlineText,
                    backOnlineText: backOnlineText,
                  ),
                Expanded(
                  child: showConnection && extendBehindAppBar
                      // The banner lies over the body, under the bar (not behind it).
                      ? Stack(
                          children: [
                            Positioned.fill(child: content),
                            Positioned(
                              top: 0,
                              left: 0,
                              right: 0,
                              child: SafeArea(
                                bottom: false,
                                child: ConnectionBanner(
                                  offlineText: offlineText,
                                  backOnlineText: backOnlineText,
                                ),
                              ),
                            ),
                          ],
                        )
                      : content,
                ),
                if (action != null)
                  // A toast stands above the docked buttons, also one shown on the page
                  // before ("Username saved.", #515).
                  ToastClearance(
                    child: DecoratedBox(
                      decoration: BoxDecoration(color: context.colors.surface0),
                      child: SafeArea(
                        top: false,
                        child: Padding(
                          padding: EdgeInsets.fromLTRB(
                            bottomGutter,
                            SolarisSpacing.s2,
                            bottomGutter,
                            SolarisSpacing.s4,
                          ),
                          child: action,
                        ),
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

/// Centres [child] at [contentMaxWidth] when there is more room; the height stays tight.
class _ContentWidth extends StatelessWidget {
  const _ContentWidth({required this.child});

  final Widget child;

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, constraints) {
      final extra = constraints.maxWidth - contentMaxWidth;
      if (!constraints.hasBoundedWidth || extra <= 0) return child;
      return Padding(
        padding: EdgeInsets.symmetric(horizontal: extra / 2),
        child: child,
      );
    },
  );
}

/// The screen's 16 dp side gutter, for content next to full-bleed rows (see
/// [SolarisScaffold.bleed]).
class Gutter extends StatelessWidget {
  const Gutter({super.key, required this.child});

  final Widget child;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
    child: child,
  );
}
