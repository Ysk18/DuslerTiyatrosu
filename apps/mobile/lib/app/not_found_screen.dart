import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../design/app_bar.dart';
import '../design/not_found.dart';
import '../design/scaffold.dart';
import 'paths.dart';
import 'screen_ids.dart';

/// M-SYSTEM-01: the one "not found" screen for every missing, hidden, blocked or deleted target
/// (C-NOT-FOUND), and for an address that matches no route. It never says why.
class NotFoundScreen extends StatelessWidget {
  const NotFoundScreen({super.key});

  static const id = ScreenIds.notFound;

  void _back(BuildContext context) {
    final navigator = Navigator.of(context);
    if (navigator.canPop()) {
      navigator.pop();
    } else {
      _home(context);
    }
  }

  void _home(BuildContext context) {
    final router = GoRouter.maybeOf(context);
    if (router != null) {
      router.go(Paths.home);
    } else {
      Navigator.of(context).popUntil((route) => route.isFirst);
    }
  }

  @override
  Widget build(BuildContext context) => SolarisScaffold(
    id: id,
    appBar: SolarisAppBar(
      id: id,
      leading: AppBarLeading.back,
      onBack: () => _back(context),
    ),
    scrollable: false,
    body: SafeArea(
      top: false,
      child: NotFound(
        id: id,
        markRoot: false,
        onBack: () => _back(context),
        onHome: () => _home(context),
      ),
    ),
  );
}
