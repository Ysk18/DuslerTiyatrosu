import 'package:flutter/material.dart';

import '../../app/screen_ids.dart';
import '../../core/test_id.dart';

/// M-SYSTEM-02: shown while the stored session is read.
class LaunchScreen extends StatelessWidget {
  const LaunchScreen({super.key});

  @override
  Widget build(BuildContext context) => TestId(
    ScreenIds.launch,
    child: Scaffold(
      body: Center(
        child: Text('SOLARIS', style: Theme.of(context).textTheme.displayLarge),
      ),
    ),
  );
}
