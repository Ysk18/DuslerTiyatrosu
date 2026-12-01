import 'package:flutter/material.dart';

import '../../app/screen_ids.dart';
import '../../core/widgets/placeholder_screen.dart';

/// Home (M-HOME-01, WBS-10.3). Placeholder until the For you shelf is built.
class HomeScreen extends StatelessWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context) => const PlaceholderScreen(
    id: ScreenIds.home,
    title: 'Home',
    workItem: 'WBS-10.3',
  );
}
