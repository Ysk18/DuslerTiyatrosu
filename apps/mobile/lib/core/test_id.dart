import 'package:flutter/widgets.dart';

/// Whether [id] follows the test id convention (`apps/mobile/CLAUDE.md`, "Test ids").
bool isValidTestId(String id) => throw UnimplementedError();

/// Gives [child] a stable id for tests.
class TestId extends StatelessWidget {
  TestId(this.id, {required this.child}) : super(key: ValueKey<String>(id));

  final String id;
  final Widget child;

  @override
  Widget build(BuildContext context) => throw UnimplementedError();
}
