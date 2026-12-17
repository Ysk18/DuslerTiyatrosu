import 'package:flutter/widgets.dart';

import '../../app/placeholder_screen.dart';
import '../../app/screen_ids.dart';

/// M-NOTIF-01: the notifications pull request brings the screen.
class NotificationsScreen extends StatelessWidget {
  const NotificationsScreen({super.key});

  @override
  Widget build(BuildContext context) =>
      const PlaceholderScreen(id: ScreenIds.notifications);
}
