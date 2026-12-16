import 'package:flutter/widgets.dart';

/// Over every screen (`MaterialApp.builder`): the in-app notification banner (M-NOTIF-02) goes
/// here. It sits above the router's navigator, so it opens a notification's target with [open]
/// (the router's `push`), not with `context.push`. For now it shows [child] only.
class SocialOverlay extends StatelessWidget {
  const SocialOverlay({
    super.key,
    required this.open,
    this.location,
    required this.child,
  });

  final void Function(String path) open;
  final String Function()? location;
  final Widget child;

  @override
  Widget build(BuildContext context) => child;
}
