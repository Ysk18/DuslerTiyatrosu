import 'package:flutter/widgets.dart';

import '../core/live/live_connection.dart';
import 'app_scope.dart';

/// Live updates for a screen while it is open: mix it into the screen's `State` and override
/// [onLiveFrame] and [onLiveResync]. Without a live connection (tests that leave it out) nothing
/// is heard.
mixin LiveUpdates<T extends StatefulWidget> on State<T> {
  VoidCallback? _stopListening;

  /// A frame from the server, such as `chat.message`.
  void onLiveFrame(LiveFrame frame) {}

  /// The connection (re)opened: reload what the screen shows over REST.
  void onLiveResync() {}

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _stopListening ??= AppScope.of(context).live?.listen(
      LiveListener(
        frame: (frame) {
          if (mounted) onLiveFrame(frame);
        },
        resync: () {
          if (mounted) onLiveResync();
        },
      ),
    );
  }

  @override
  void dispose() {
    _stopListening?.call();
    super.dispose();
  }
}
