import 'package:flutter/material.dart';

import '../../theme/solaris_theme.dart';
import '../test_id.dart';

/// A screen the shell routes to before its feature is built. It names the work item that
/// builds it, so nobody mistakes it for a finished screen.
class PlaceholderScreen extends StatelessWidget {
  const PlaceholderScreen({
    super.key,
    required this.id,
    required this.title,
    required this.workItem,
    this.actions = const [],
  });

  /// The screen's design ID, also its test id.
  final String id;
  final String title;

  /// The Project Plan work item that builds the real screen.
  final String workItem;
  final List<Widget> actions;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return TestId(
      id,
      child: Scaffold(
        appBar: AppBar(title: Text(title), actions: actions),
        body: Center(
          child: Padding(
            padding: const EdgeInsets.all(24),
            child: Text(
              '$title is built in $workItem.\nDesign: $id',
              textAlign: TextAlign.center,
              style: text.bodyMedium?.copyWith(
                color: context.palette.textSecondary,
              ),
            ),
          ),
        ),
      ),
    );
  }
}
