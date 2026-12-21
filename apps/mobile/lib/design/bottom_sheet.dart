import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// Opens a C-BOTTOM-SHEET: `surface.3`, 20 dp top corners, over the scrim. The sheet scrolls and
/// rises with the keyboard. [busy] sheets cannot be dragged or dismissed while a request runs:
/// pass `isDismissible: false, enableDrag: false` and wrap the content in a `PopScope`.
Future<T?> showSolarisSheet<T>({
  required BuildContext context,
  required WidgetBuilder builder,
  bool isDismissible = true,
  bool enableDrag = true,
  bool useRootNavigator = true,
}) => showModalBottomSheet<T>(
  context: context,
  builder: builder,
  isScrollControlled: true,
  useSafeArea: true,
  isDismissible: isDismissible,
  enableDrag: enableDrag,
  useRootNavigator: useRootNavigator,
  showDragHandle: false,
);

/// The content of a C-BOTTOM-SHEET: the decorative drag handle, an optional Close button, the
/// display [title], the [text], the [content] and the [actions] stacked full width (the primary or
/// destructive one first, then Cancel). Focus stays inside the sheet (it is a modal route).
class SolarisBottomSheet extends StatelessWidget {
  const SolarisBottomSheet({
    super.key,
    this.id,
    this.title,
    this.text,
    this.content,
    this.actions = const [],
    this.showClose = false,
    this.onClose,
    this.titleTrailing,
    this.pinActions = false,
  });

  /// The sheet's test id (a screen or sheet id: `M-SAFETY-01`).
  final String? id;
  final String? title;
  final String? text;

  /// Fields, lists or a picture between the text and the actions.
  final Widget? content;
  final List<Widget> actions;

  /// A Close button at the top end (sheets without a Cancel action).
  final bool showClose;
  final VoidCallback? onClose;

  /// A small action on the title's row ("Clear all" on the Filters sheet).
  final Widget? titleTrailing;

  /// Keeps the [actions] docked under the scrolling content, so a tall sheet never hides its
  /// main button below the screen (the Filters sheet's "Show films", UI-054).
  final bool pinActions;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final keyboard = MediaQuery.viewInsetsOf(context).bottom;
    final pinned = pinActions && actions.isNotEmpty;
    final actionColumn = Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        for (var i = 0; i < actions.length; i++) ...[
          if (i > 0) const SizedBox(height: SolarisSpacing.s2),
          actions[i],
        ],
      ],
    );
    final scroll = SingleChildScrollView(
      padding: EdgeInsets.fromLTRB(
        SolarisSpacing.s6,
        SolarisSpacing.s3,
        SolarisSpacing.s6,
        pinned ? SolarisSpacing.s4 : SolarisSpacing.s6,
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          ExcludeSemantics(
            child: Center(
              child: Container(
                width: 36,
                height: 4,
                decoration: BoxDecoration(
                  color: colors.outlineStrong,
                  borderRadius: BorderRadius.circular(2),
                ),
              ),
            ),
          ),
          if (showClose)
            Align(
              alignment: Alignment.centerRight,
              child: withTestId(
                id == null ? null : '$id.close',
                IconButton(
                  tooltip: 'Close',
                  onPressed: onClose ?? () => Navigator.of(context).maybePop(),
                  icon: Icon(
                    Symbols.close_rounded,
                    color: colors.textSecondary,
                  ),
                ),
              ),
            )
          else
            const SizedBox(height: SolarisSpacing.s5),
          if (title != null)
            Row(
              children: [
                Expanded(
                  child: Semantics(
                    header: true,
                    child: DisplayText(title!, style: type.displayM),
                  ),
                ),
                ?titleTrailing,
              ],
            ),
          if (text != null) ...[
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              text!,
              style: type.bodyL.copyWith(color: colors.textSecondary),
            ),
          ],
          if (content != null) ...[
            if (title != null || text != null)
              const SizedBox(height: SolarisSpacing.s4),
            content!,
          ],
          if (actions.isNotEmpty && !pinned) ...[
            const SizedBox(height: SolarisSpacing.s6),
            actionColumn,
          ],
        ],
      ),
    );
    return withTestId(
      id,
      Padding(
        padding: EdgeInsets.only(bottom: keyboard),
        child: SafeArea(
          top: false,
          child: pinned
              ? Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Flexible(child: scroll),
                    DecoratedBox(
                      decoration: BoxDecoration(
                        border: Border(
                          top: BorderSide(color: colors.outlineSubtle),
                        ),
                      ),
                      child: Padding(
                        padding: const EdgeInsets.fromLTRB(
                          SolarisSpacing.s6,
                          SolarisSpacing.s3,
                          SolarisSpacing.s6,
                          SolarisSpacing.s4,
                        ),
                        child: actionColumn,
                      ),
                    ),
                  ],
                )
              : scroll,
        ),
      ),
    );
  }
}
