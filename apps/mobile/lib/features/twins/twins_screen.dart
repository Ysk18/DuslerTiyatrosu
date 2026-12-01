import 'package:flutter/material.dart';

import '../../app/screen_ids.dart';
import '../../core/test_id.dart';

/// Film twins (M-TWINS-02, WBS-9.3). Placeholder until the screen is built.
class TwinsScreen extends StatelessWidget {
  const TwinsScreen({super.key});

  @override
  Widget build(BuildContext context) =>
      TestId(ScreenIds.twins, child: const Scaffold());
}
