import 'package:flutter/widgets.dart';
import 'package:go_router/go_router.dart';

import '../core/session/session_controller.dart';

/// The Solaris app: theme, router and session.
class SolarisApp extends StatelessWidget {
  const SolarisApp({super.key, required this.session});

  final SessionController session;

  /// The router of the app around [context].
  static GoRouter routerOf(BuildContext context) => throw UnimplementedError();

  @override
  Widget build(BuildContext context) => throw UnimplementedError();
}
