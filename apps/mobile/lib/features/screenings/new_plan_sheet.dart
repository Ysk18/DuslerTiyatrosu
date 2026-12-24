import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';

/// M-NIGHT-01: the room's "New…" sheet from the + in the composer. A room offers a Movie Night
/// and a Film Event; a private conversation only a Movie Night ([other] names the other
/// person: "Just you and Selin"). Choosing one opens its form (M-NIGHT-02, M-EVENT-01).
///
/// Test ids: `M-NIGHT-01`, `.new-movie-night`, `.new-film-event`.
Future<void> showNewPlanSheet(
  BuildContext context, {
  required String roomId,
  required bool direct,
  String? other,
}) => showSolarisSheet<void>(
  context: context,
  builder: (sheetContext) => SolarisBottomSheet(
    id: ScreenIds.newPlan,
    title: 'New…',
    content: Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        _PlanRow(
          id: '${ScreenIds.newPlan}.new-movie-night',
          icon: Symbols.live_tv_rounded,
          label: 'New Movie Night',
          text: direct
              ? (other == null ? 'Just the two of you' : 'Just you and $other')
              : 'Vote on a film, then watch together online',
          onTap: () {
            Navigator.of(sheetContext).pop();
            context.push(Paths.newNight(roomId));
          },
        ),
        if (!direct)
          _PlanRow(
            id: '${ScreenIds.newPlan}.new-film-event',
            icon: Symbols.confirmation_number_rounded,
            label: 'New Film Event',
            text: 'Meet at a real screening',
            onTap: () {
              Navigator.of(sheetContext).pop();
              context.push(Paths.newEvent(roomId));
            },
          )
        else
          Padding(
            padding: const EdgeInsets.only(top: SolarisSpacing.s3),
            child: Text(
              'Film Events can be created in rooms.',
              style: sheetContext.type.bodyM.copyWith(
                color: sheetContext.colors.textSecondary,
              ),
            ),
          ),
      ],
    ),
  ),
);

class _PlanRow extends StatelessWidget {
  const _PlanRow({
    required this.id,
    required this.icon,
    required this.label,
    required this.text,
    required this.onTap,
  });

  final String id;
  final IconData icon;
  final String label;
  final String text;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return TestId(
      id,
      child: Semantics(
        button: true,
        label: '$label. $text',
        excludeSemantics: true,
        child: InkWell(
          borderRadius: BorderRadius.circular(SolarisRadius.m),
          onTap: onTap,
          child: Padding(
            padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
            child: Row(
              children: [
                Container(
                  width: 44,
                  height: 44,
                  decoration: BoxDecoration(
                    color: colors.accentContainer,
                    borderRadius: BorderRadius.circular(SolarisRadius.m),
                  ),
                  child: Icon(icon, color: colors.accentText),
                ),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        label,
                        style: type.titleM.copyWith(color: colors.textPrimary),
                      ),
                      Text(
                        text,
                        style: type.bodyM.copyWith(color: colors.textSecondary),
                      ),
                    ],
                  ),
                ),
                Icon(Symbols.chevron_right_rounded, color: colors.textTertiary),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
