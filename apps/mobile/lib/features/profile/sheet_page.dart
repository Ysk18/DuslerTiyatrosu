import 'package:flutter/material.dart';

/// A route shown as a bottom sheet over the page it was opened from (M-DIARY-01: the log sheet
/// over the film page). Dragging does not close it, because a drag would skip the question about
/// unsaved changes; Close, Back and a tap beside the sheet ask it (`PopScope`).
class SheetPage extends Page<Object?> {
  const SheetPage({
    super.key,
    super.name,
    super.arguments,
    required this.child,
  });

  final Widget child;

  @override
  Route<Object?> createRoute(BuildContext context) => _SheetRoute(
    settings: this,
    builder: (context) => (ModalRoute.of(context)!.settings as SheetPage).child,
    isScrollControlled: true,
    useSafeArea: true,
    enableDrag: false,
    modalBarrierColor: Theme.of(context).bottomSheetTheme.modalBarrierColor,
  );
}

class _SheetRoute extends ModalBottomSheetRoute<Object?> {
  _SheetRoute({
    required super.settings,
    required super.builder,
    required super.isScrollControlled,
    super.useSafeArea,
    super.enableDrag,
    super.modalBarrierColor,
  });

  /// Opened by a link there is no page below: an empty one stands in for it, which also carries
  /// the toast over to the next page.
  @override
  Widget buildModalBarrier() => isFirst
      ? Stack(
          fit: StackFit.expand,
          children: [const Scaffold(), super.buildModalBarrier()],
        )
      : super.buildModalBarrier();
}
