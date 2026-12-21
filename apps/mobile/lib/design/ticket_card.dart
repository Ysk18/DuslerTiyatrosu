import 'package:flutter/material.dart';

import '../app/paths.dart';
import '../theme/solaris_theme.dart';
import 'ids.dart';
import 'links.dart';

/// C-TICKET-CARD: a Film Event ticket on Home, with a perforated stub. The perforation is
/// decorative; screen readers hear the film, day, time and venue. With [eventId] the card opens
/// the event (M-EVENT-02). [changed] marks a new time; [cancelled] dims it.
class TicketCard extends StatelessWidget {
  const TicketCard({
    super.key,
    this.id,
    this.eventId,
    required this.eyebrow,
    required this.title,
    this.venue,
    required this.weekday,
    required this.day,
    required this.time,
    this.changed = false,
    this.cancelled = false,
    this.notchColor,
    this.leading,
    this.plainTitle = false,
  });

  final String? id;
  final String? eventId;

  /// "FILM EVENT · TOMORROW".
  final String eyebrow;
  final String title;

  /// "Kadıköy Sineması · 4 going".
  final String? venue;

  /// "SAT".
  final String weekday;

  /// "14".
  final String day;

  /// "19:30" or "NOV 19:30".
  final String time;
  final bool changed;
  final bool cancelled;

  /// The colour behind the card, for the perforation's notches (`surface.0`).
  final Color? notchColor;

  /// A poster before the text (the room's event card).
  final Widget? leading;

  /// The title as written, in body text, for an e-mail address (M-AUTH-03, RR-023): never
  /// uppercased, and a long address breaks before the @, not in the middle of the domain. Its
  /// test id is `<id>.title`.
  final bool plainTitle;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final accent = changed
        ? colors.warningText
        : cancelled
        ? colors.textTertiary
        : colors.accentText;
    final notch = notchColor ?? colors.surface0;
    final card = Opacity(
      opacity: cancelled ? 0.6 : 1,
      child: Container(
        decoration: BoxDecoration(
          color: colors.surface2,
          borderRadius: BorderRadius.circular(SolarisRadius.ticket),
          boxShadow: SolarisElevation.level1,
        ),
        child: IntrinsicHeight(
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Expanded(
                child: Padding(
                  padding: const EdgeInsets.all(SolarisSpacing.s4),
                  child: Row(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      if (leading != null) ...[
                        leading!,
                        const SizedBox(width: SolarisSpacing.s3),
                      ],
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Text(
                              eyebrow.toUpperCase(),
                              style: type.monoS.copyWith(color: accent),
                            ),
                            const SizedBox(height: SolarisSpacing.s1 + 2),
                            if (plainTitle)
                              withTestId(
                                id == null ? null : '$id.title',
                                Text(
                                  // A zero-width space lets the line break before the @.
                                  title.replaceFirst('@', '\u200B@'),
                                  semanticsLabel: title,
                                  maxLines: 3,
                                  overflow: TextOverflow.ellipsis,
                                  style: type.titleL.copyWith(
                                    color: colors.textPrimary,
                                  ),
                                ),
                              )
                            else
                              Text(
                                title.toUpperCase(),
                                maxLines: 3,
                                overflow: TextOverflow.ellipsis,
                                style: type.displayS.copyWith(
                                  decoration: cancelled
                                      ? TextDecoration.lineThrough
                                      : null,
                                  decorationColor: colors.textTertiary,
                                ),
                              ),
                            if (venue != null) ...[
                              const SizedBox(height: SolarisSpacing.s1 + 2),
                              Text(
                                venue!,
                                maxLines: 2,
                                overflow: TextOverflow.ellipsis,
                                style: type.bodyM.copyWith(
                                  color: colors.textSecondary,
                                ),
                              ),
                            ],
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
              ),
              _Perforation(notch: notch, line: colors.outlineSubtle),
              SizedBox(
                width: 84,
                child: Column(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Text(
                      weekday.toUpperCase(),
                      style: type.monoS.copyWith(color: colors.textSecondary),
                    ),
                    Text(
                      day,
                      style: type.displayL.copyWith(
                        fontWeight: FontWeight.w900,
                        fontVariations: const [FontVariation('wght', 900)],
                        fontSize: SolarisText.displayL.fontSize! + 4,
                      ),
                    ),
                    Text(
                      time.toUpperCase(),
                      style: type.monoS.copyWith(
                        color: changed
                            ? colors.warningText
                            : colors.textSecondary,
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
    final label = [
      eyebrow,
      title,
      '$weekday $day',
      time,
      ?venue,
      if (changed) 'time changed',
      if (cancelled) 'cancelled',
    ].join(', ');
    final event = eventId;
    if (event == null) {
      return withTestId(
        id,
        Semantics(label: label, excludeSemantics: true, child: card),
      );
    }
    return AppLink(id: id, path: Paths.event(event), label: label, child: card);
  }
}

class _Perforation extends StatelessWidget {
  const _Perforation({required this.notch, required this.line});

  final Color notch;
  final Color line;

  @override
  Widget build(BuildContext context) => SizedBox(
    width: 2,
    child: CustomPaint(
      painter: _PerforationPainter(notch: notch, line: line),
    ),
  );
}

class _PerforationPainter extends CustomPainter {
  const _PerforationPainter({required this.notch, required this.line});

  final Color notch;
  final Color line;

  @override
  void paint(Canvas canvas, Size size) {
    final x = size.width / 2;
    final dash = Paint()
      ..color = line
      ..strokeWidth = 2;
    for (var y = 14.0; y < size.height - 14; y += 8) {
      canvas.drawLine(Offset(x, y), Offset(x, y + 4), dash);
    }
    final hole = Paint()..color = notch;
    canvas.drawCircle(Offset(x, 0), 10, hole);
    canvas.drawCircle(Offset(x, size.height), 10, hole);
  }

  @override
  bool shouldRepaint(_PerforationPainter old) =>
      old.notch != notch || old.line != line;
}
