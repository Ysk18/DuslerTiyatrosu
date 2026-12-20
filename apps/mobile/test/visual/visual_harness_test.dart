@Tags(['visual'])
library;

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/design.dart';

import 'visual_harness.dart';

/// A scope above the app, as AppScope is in the real app.
class _Scope extends InheritedWidget {
  const _Scope({required super.child});

  @override
  bool updateShouldNotify(_Scope oldWidget) => false;
}

void main() {
  testWidgets(
    'shoot: `around` puts a scope above the app, so a root sheet finds it',
    (tester) async {
      await shoot(
        tester,
        Builder(
          builder: (context) => Center(
            child: TextButton(
              key: const ValueKey('open'),
              onPressed: () => showSolarisSheet<void>(
                context: context,
                builder: (sheet) => Text(
                  sheet.dependOnInheritedWidgetOfExactType<_Scope>() == null
                      ? 'no scope'
                      : 'scope',
                ),
              ),
              child: const Text('open'),
            ),
          ),
        ),
        'harness-around',
        around: (app) => _Scope(child: app),
        then: () => tester.tap(find.byKey(const ValueKey('open'))),
      );
      expect(find.text('scope'), findsOneWidget);
    },
  );
}
