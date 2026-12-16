import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:share_plus/share_plus.dart';

import '../../core/api/api_config.dart';
import '../safety/safety_menu.dart';
import 'profile_parts.dart';

/// The web app's page at [path] (`/u/ada`, `/lists/…`): the link "Share cinema" and "Share
/// list" send, since the app has no deep links.
Uri webLink(String path, {String? webBaseUrl}) {
  final base = Uri.parse(webBaseUrl ?? ApiConfig.webBaseUrl());
  final prefix = base.path.endsWith('/')
      ? base.path.substring(0, base.path.length - 1)
      : base.path;
  return base.replace(path: '$prefix$path');
}

/// Opens the system share sheet with [link]. Where it cannot open, the link is copied instead
/// ("Link copied", or "Couldn't copy the link."; copy.md, `W-PROFILE-01.link-copied`).
Future<void> shareLink(BuildContext context, Uri link) async {
  final box = context.findRenderObject() as RenderBox?;
  final origin = box == null || !box.hasSize
      ? null
      : box.localToGlobal(Offset.zero) & box.size;
  try {
    await SharePlus.instance.share(
      ShareParams(text: '$link', sharePositionOrigin: origin),
    );
  } on Exception {
    // No share sheet here (PlatformException, or no plugin in a test or an odd build).
    try {
      await Clipboard.setData(ClipboardData(text: '$link'));
      if (context.mounted) showToast(context, 'Link copied');
    } on Exception {
      if (context.mounted) showToast(context, "Couldn't copy the link.");
    }
  }
}

/// The "Share …" entry of a ⋯ menu: `<menu id>.share`.
SafetyMenuItem shareItem(
  BuildContext context, {
  required String menuId,
  required String label,
  required Uri link,
}) => SafetyMenuItem(
  id: '$menuId.share',
  icon: Icons.ios_share,
  label: label,
  onSelected: () => shareLink(context, link),
);
