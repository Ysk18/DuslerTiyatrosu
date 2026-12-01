import 'package:flutter/material.dart';

import '../../app/app_shell.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import 'for_you_shelf.dart';

/// Home (M-HOME-01). For now only the For you shelf (WBS-10.3); the other sections of the
/// design come with their features.
class HomeScreen extends StatelessWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context) => TestId(
    ScreenIds.home,
    child: Scaffold(
      appBar: AppBar(
        title: const Text('Home'),
        actions: const [BellButton(screenId: ScreenIds.home)],
      ),
      body: ListView(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s4),
        children: const [ForYouShelf()],
      ),
    ),
  );
}
