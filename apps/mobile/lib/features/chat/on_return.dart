import 'package:flutter/widgets.dart';

/// Reads a screen again when the user comes back to it from a page that covered it: a room was
/// renamed, or somebody was blocked, on the way. A sheet or dialog over the screen does not
/// count, since the screen stays in view under it. Mix it into the screen's `State`.
mixin OnReturn<T extends StatefulWidget> on State<T> {
  bool? _inView;

  /// The user is back on this screen.
  void onReturn();

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    // A page that is fully covered by another one has its tickers off (`Overlay`).
    final inView = TickerMode.valuesOf(context).enabled;
    if (_inView == false && inView) {
      // After this build: the screen may call setState.
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) onReturn();
      });
    }
    _inView = inView;
  }
}
