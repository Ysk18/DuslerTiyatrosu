import 'package:flutter/material.dart';

import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'block_sheet.dart';
import 'report_sheet.dart';

/// One of the owner's own entries in a ⋯ menu ("Share event", "Room info").
class SafetyMenuItem {
  const SafetyMenuItem({
    required this.id,
    required this.icon,
    required this.label,
    required this.onSelected,
  });

  final String id;
  final IconData icon;
  final String label;
  final VoidCallback onSelected;
}

/// The ⋯ menu where Report and Block live (FR-02.11, design E1–E7): the owner's [items] first,
/// then "Report …" (the report sheet's title), then "Block @{username}" in the danger color for
/// what a user wrote ([ReportTarget.canAlsoBlock]). Rooms, Movie Nights and Film Events get
/// Report only. Never show it on my own cinema or content (design E6, E7).
///
/// Test ids: the button is [id] (`M-FILM-01.review.more`), the entries `<id>.report` and
/// `<id>.block`. [onBlocked] runs once the author is blocked, here or through "Also block" after
/// a report: the screen then leaves their content (close the cinema, drop the review).
class SafetyMenuButton extends StatelessWidget {
  const SafetyMenuButton({
    super.key,
    required this.id,
    required this.target,
    this.items = const [],
    this.onBlocked,
  });

  final String id;
  final ReportTarget target;
  final List<SafetyMenuItem> items;
  final VoidCallback? onBlocked;

  Future<void> _report(BuildContext context) async {
    final result = await showReportSheet(context, target);
    if (result == ReportResult.sentAndBlocked) onBlocked?.call();
  }

  Future<void> _block(BuildContext context) async {
    final author = target.author!;
    final result = await showBlockSheet(
      context,
      userId: author.id,
      username: author.username,
    );
    if (result == BlockResult.blocked) onBlocked?.call();
  }

  @override
  Widget build(BuildContext context) {
    final danger = context.palette.dangerText;
    final dangerStyle = Theme.of(context).textTheme.bodyLarge
        ?.copyWith(color: danger);
    final author = target.author;
    return TestId(
      id,
      child: PopupMenuButton<VoidCallback>(
        icon: const Icon(Icons.more_vert),
        tooltip: 'More',
        // Runs after the menu closed, so a sheet can open from here.
        onSelected: (action) => action(),
        // The sheets open from this button's context: the menu's own is gone by then.
        itemBuilder: (_) => [
          for (final item in items)
            _entry(item.id, item.icon, item.label, item.onSelected),
          _entry(
            '$id.report',
            Icons.flag_outlined,
            target.title,
            () => _report(context),
          ),
          if (target.canAlsoBlock && author != null)
            _entry(
              '$id.block',
              Icons.block,
              'Block @${author.username}',
              () => _block(context),
              color: danger,
              style: dangerStyle,
            ),
        ],
      ),
    );
  }

  PopupMenuItem<VoidCallback> _entry(
    String id,
    IconData icon,
    String label,
    VoidCallback action, {
    Color? color,
    TextStyle? style,
  }) => PopupMenuItem(
    value: action,
    child: TestId(
      id,
      child: Row(
        children: [
          Icon(icon, color: color),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(child: Text(label, style: style)),
        ],
      ),
    ),
  );
}
