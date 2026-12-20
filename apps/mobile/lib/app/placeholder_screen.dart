import 'package:flutter/material.dart';

import '../design/app_bar.dart';
import '../design/scaffold.dart';
import '../theme/solaris_theme.dart';
import 'screen_ids.dart';
import 'shell_actions.dart';

/// A screen the router opens before its area builds it. It shows the design ID and the screen
/// name (from `design/screen-map.md`), so nobody mistakes it for a finished screen; [details]
/// lists what the route passed (path parameters, query), so a routing test can check them.
///
/// [tabRoot] gives it the tab root's app bar: the bell (`<id>.bell`) and, with [settings], the
/// Settings button (`<id>.settings`).
class PlaceholderScreen extends StatelessWidget {
  const PlaceholderScreen({
    super.key,
    required this.id,
    this.title,
    this.details = const {},
    this.tabRoot = false,
    this.settings = false,
  });

  /// The screen's design ID, also its test id.
  final String id;

  /// Defaults to the screen-map name.
  final String? title;
  final Map<String, String?> details;
  final bool tabRoot;
  final bool settings;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final name = title ?? ScreenIds.names[id] ?? id;
    return SolarisScaffold(
      id: id,
      appBar: SolarisAppBar(
        title: name,
        leading: tabRoot ? AppBarLeading.none : null,
        actions: [
          if (tabRoot) NotificationsBell(screenId: id),
          if (settings) SettingsAction(screenId: id),
        ],
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const SizedBox(height: SolarisSpacing.s6),
          Text(id, style: type.monoS.copyWith(color: colors.accentText)),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            '$name is being rebuilt from the design.',
            style: type.bodyL.copyWith(color: colors.textSecondary),
          ),
          for (final MapEntry(:key, :value) in details.entries)
            if (value != null)
              Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                child: Text(
                  '$key: $value',
                  style: type.monoS.copyWith(color: colors.textTertiary),
                ),
              ),
        ],
      ),
    );
  }
}
