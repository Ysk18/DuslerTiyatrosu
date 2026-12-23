import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../core/session/session_controller.dart';
import '../design/toast.dart';
import '../features/social/overlay.dart';
import '../theme/solaris_theme.dart';
import 'router.dart';

/// The Solaris app: theme, router and session. The app is dark (the design's app theme); the
/// light theme exists for the few light surfaces (`SolarisTheme.light()`).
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
  final _messenger = GlobalKey<ScaffoldMessengerState>();
  late int _epoch = widget.session.epoch;

  @override
  void initState() {
    super.initState();
    widget.session.addListener(_sessionChanged);
  }

  /// Another session (log out, expiry, the next login): the last one's messages go with it.
  void _sessionChanged() {
    if (_epoch == widget.session.epoch) return;
    _epoch = widget.session.epoch;
    clearToasts(_messenger.currentState);
  }

  @override
  void dispose() {
    widget.session.removeListener(_sessionChanged);
    _router.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => MaterialApp.router(
    title: 'Solaris',
    debugShowCheckedModeBanner: false,
    theme: SolarisTheme.dark(),
    darkTheme: SolarisTheme.dark(),
    themeMode: ThemeMode.dark,
    routerConfig: _router,
    scaffoldMessengerKey: _messenger,
    // M-NOTIF-02: arrivals show over every screen (the social area).
    builder: (context, child) => SocialOverlay(
      open: (path) => unawaited(_router.push(path)),
      location: () => _router.state.uri.toString(),
      child: child ?? const SizedBox.shrink(),
    ),
  );
}
