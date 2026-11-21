import 'package:flutter/widgets.dart';

final _testIdPattern = RegExp(
  r'^[MWEC](-[A-Z0-9]+)+(\.[a-z0-9]+(-[a-z0-9]+)*)*$',
);

/// Whether [id] follows the test id convention (`apps/mobile/CLAUDE.md`, "Test ids"): a frozen
/// design ID (`M-HOME-01`, `C-BOTTOM-NAV`), optionally followed by `.`-separated kebab-case
/// element names (`M-AUTH-04.log-in`, `M-NIGHT-04.card.yes`).
bool isValidTestId(String id) => _testIdPattern.hasMatch(id);

/// Gives [child] a stable id for tests.
///
/// Widget and integration tests find it with `find.byKey(ValueKey('<id>'))`; device-level tools
/// (Appium, Maestro) see it as the semantics identifier, which is the Android `resource-id` and
/// the iOS `accessibilityIdentifier`.
class TestId extends StatelessWidget {
  TestId(this.id, {required this.child})
    : assert(isValidTestId(id), 'Test id "$id" does not follow the convention'),
      super(key: ValueKey<String>(id));

  final String id;
  final Widget child;

  @override
  Widget build(BuildContext context) =>
      Semantics(container: true, identifier: id, child: child);
}
