import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// The two sizes of C-COUNTDOWN.
enum CountdownKind {
  /// The film leader (Movie Night result and countdown screens).
  large,

  /// A chip ("Closes in 5d 8h").
  inline,
}

/// "5d 8h", "2h 14m", "14m", "42s": days, hours and minutes; seconds only in the last minute.
String shortWait(Duration left) {
  if (left <= Duration.zero) return '0s';
  final d = left.inDays;
  final h = left.inHours % 24;
  final m = left.inMinutes % 60;
  if (d > 0) return h > 0 ? '${d}d ${h}h' : '${d}d';
  final hours = left.inHours;
  if (hours > 0) return m > 0 ? '${hours}h ${m}m' : '${hours}h';
  if (left.inMinutes > 0) return '${left.inMinutes}m';
  return '${left.inSeconds}s';
}

/// "2 days 21 hours", for screen readers.
String spokenWait(Duration left) {
  String unit(int n, String name) => '$n $name${n == 1 ? '' : 's'}';
  if (left <= Duration.zero) return 'now';
  final d = left.inDays;
  final h = left.inHours % 24;
  final m = left.inMinutes % 60;
  if (d > 0) return [unit(d, 'day'), if (h > 0) unit(h, 'hour')].join(' ');
  if (left.inHours > 0) {
    return [unit(left.inHours, 'hour'), if (m > 0) unit(m, 'minute')].join(' ');
  }
  if (left.inMinutes > 0) return unit(left.inMinutes, 'minute');
  return unit(left.inSeconds, 'second');
}

/// C-COUNTDOWN: the time left until [target]. It is a timer for screen readers with the full
/// words ("Starts in 2 days 21 hours"). The large film leader sweeps once a second; under
/// reduced motion it shows the number only and updates once a minute. [onDone] runs once when
/// the time is up.
class Countdown extends StatefulWidget {
  const Countdown({
    super.key,
    this.id,
    required this.target,
    this.kind = CountdownKind.inline,
    this.prefix = 'Starts in',
    this.onDone,
    this.now,
  });

  final String? id;
  final DateTime target;
  final CountdownKind kind;

  /// "Starts in", "Closes in".
  final String prefix;
  final VoidCallback? onDone;

  /// The clock (tests).
  final DateTime Function()? now;

  @override
  State<Countdown> createState() => _CountdownState();
}

class _CountdownState extends State<Countdown> {
  Timer? _timer;
  bool _done = false;

  DateTime _now() => (widget.now ?? DateTime.now)();
  Duration get _left => widget.target.difference(_now());

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _schedule();
  }

  @override
  void didUpdateWidget(Countdown old) {
    super.didUpdateWidget(old);
    if (old.target != widget.target) {
      _done = false;
      _schedule();
    }
  }

  void _schedule() {
    _timer?.cancel();
    final everyMinute =
        context.reduceMotion && _left > const Duration(minutes: 1);
    _timer = Timer.periodic(
      everyMinute ? const Duration(minutes: 1) : const Duration(seconds: 1),
      (_) => _tick(),
    );
  }

  void _tick() {
    if (!mounted) return;
    if (_left <= Duration.zero) {
      _timer?.cancel();
      if (!_done) {
        _done = true;
        widget.onDone?.call();
      }
    }
    setState(() {});
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final left = _left;
    final spoken = '${widget.prefix} ${spokenWait(left)}';
    final Widget body;
    if (widget.kind == CountdownKind.inline) {
      body = Container(
        height: 36,
        padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s3 - 2),
        decoration: BoxDecoration(
          border: Border.all(color: colors.outlineStrong),
          borderRadius: BorderRadius.circular(SolarisRadius.s),
        ),
        child: Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Symbols.timer_rounded, size: 16, color: colors.accentText),
            const SizedBox(width: SolarisSpacing.s1 + 2),
            Text(
              '${widget.prefix} ${shortWait(left)}',
              style: type.labelL.copyWith(
                fontFamily: SolarisFonts.mono,
                fontWeight: FontWeight.w600,
              ),
            ),
          ],
        ),
      );
    } else {
      final (number, unit) = switch (left) {
        _ when left.inDays > 0 => (
          left.inDays,
          left.inDays == 1 ? 'DAY' : 'DAYS',
        ),
        _ when left.inHours > 0 => (
          left.inHours,
          left.inHours == 1 ? 'HOUR' : 'HOURS',
        ),
        _ when left.inMinutes > 0 => (left.inMinutes, 'MIN'),
        _ => (left.inSeconds < 0 ? 0 : left.inSeconds, 'SEC'),
      };
      final second = context.reduceMotion
          ? 0.0
          : (left.inMilliseconds % 1000) / 1000;
      body = Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            width: 160,
            height: 120,
            decoration: BoxDecoration(
              border: Border.all(color: colors.textSecondary, width: 2),
              borderRadius: BorderRadius.circular(10),
            ),
            clipBehavior: Clip.antiAlias,
            child: CustomPaint(
              painter: _LeaderPainter(
                sweep: context.reduceMotion ? 0 : 1 - second,
                line: colors.textSecondary,
                ring: colors.textPrimary,
                fill: colors.textPrimary.withValues(alpha: 0.22),
              ),
              child: Center(
                child: Text(
                  '$number',
                  style: type.displayXl.copyWith(
                    fontSize: SolarisText.displayXl.fontSize! + 16,
                    fontWeight: FontWeight.w900,
                    fontVariations: const [FontVariation('wght', 900)],
                  ),
                ),
              ),
            ),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            '$unit · ${shortWait(left).toUpperCase()}',
            style: type.monoS.copyWith(color: colors.textSecondary),
          ),
        ],
      );
    }
    return withTestId(
      widget.id,
      Semantics(
        label: spoken,
        liveRegion: false,
        excludeSemantics: true,
        child: body,
      ),
    );
  }
}

class _LeaderPainter extends CustomPainter {
  const _LeaderPainter({
    required this.sweep,
    required this.line,
    required this.ring,
    required this.fill,
  });

  /// 0–1 of the current second's sweep.
  final double sweep;
  final Color line;
  final Color ring;
  final Color fill;

  @override
  void paint(Canvas canvas, Size size) {
    final c = size.center(Offset.zero);
    final linePaint = Paint()
      ..color = line
      ..strokeWidth = 1;
    if (sweep > 0) {
      canvas.drawArc(
        Rect.fromCircle(center: c, radius: 48),
        -math.pi / 2,
        math.pi * 2 * sweep,
        true,
        Paint()..color = fill,
      );
    }
    canvas.drawLine(Offset(0, c.dy), Offset(size.width, c.dy), linePaint);
    canvas.drawLine(Offset(c.dx, 0), Offset(c.dx, size.height), linePaint);
    canvas.drawCircle(
      c,
      47,
      Paint()
        ..color = ring
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2,
    );
    canvas.drawCircle(
      c,
      37.5,
      Paint()
        ..color = line
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1,
    );
  }

  @override
  bool shouldRepaint(_LeaderPainter old) =>
      old.sweep != sweep || old.line != line || old.ring != ring;
}
