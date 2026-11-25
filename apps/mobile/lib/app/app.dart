import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../core/session/session_controller.dart';
import '../theme/solaris_theme.dart';
import 'router.dart';

/// The Solaris app: theme, router and session.
class SolarisApp extends StatefulWidget {
  const SolarisApp({super.key, required this.session});

  final SessionController session;

  /// The router of the app around [context].
  static GoRouter routerOf(BuildContext context) => GoRouter.of(context);

  @override
  State<SolarisApp> createState() => _SolarisAppState();
}

class _SolarisAppState extends State<SolarisApp> {
  late final GoRouter _router = buildRouter(widget.session);

  @override
  void dispose() {
    _router.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => MaterialApp.router(
    title: 'Solaris',
    debugShowCheckedModeBanner: false,
    theme: SolarisTheme.dark(),
    routerConfig: _router,
  );
}
