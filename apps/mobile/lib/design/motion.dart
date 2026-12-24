import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';

/// A control that gives way under the finger ([scale]) and springs back. A tap shorter than the
/// way down still plays it whole, so a quick tap is felt too. Nothing moves under reduced motion.
///
/// [builder] draws the control and gives `onPress` to its `InkWell.onHighlightChanged`, so only a
/// press that the control takes moves it.
class PressScale extends StatefulWidget {
  const PressScale({super.key, this.scale = 0.97, required this.builder});

  final double scale;
  final Widget Function(BuildContext context, ValueChanged<bool> onPress)
  builder;

  @override
  State<PressScale> createState() => _PressScaleState();
}

class _PressScaleState extends State<PressScale>
    with SingleTickerProviderStateMixin {
  late final AnimationController _press =
      AnimationController(
        vsync: this,
        duration: SolarisMotion.instant,
        reverseDuration: SolarisMotion.fast,
      )..addStatusListener((status) {
        if (status == AnimationStatus.completed && !_down) _press.reverse();
      });
  late final Animation<double> _scale = _press.drive(
    Tween(
      begin: 1.0,
      end: widget.scale,
    ).chain(CurveTween(curve: SolarisMotion.standard)),
  );
  bool _down = false;

  void _onPress(bool down) {
    if (_down == down) return;
    _down = down;
    if (down) {
      if (!context.reduceMotion) _press.forward();
    } else if (_press.status == AnimationStatus.completed) {
      _press.reverse();
    }
  }

  @override
  void dispose() {
    _press.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) =>
      ScaleTransition(scale: _scale, child: widget.builder(context, _onPress));
}

/// The `frameBuilder` of a poster or photo: the picture fades in once it is there, instead of
/// appearing at a stroke. One that is already in memory just stays.
Widget fadeInImage(
  BuildContext context,
  Widget child,
  int? frame,
  bool wasSynchronouslyLoaded,
) => wasSynchronouslyLoaded
    ? child
    : AnimatedOpacity(
        opacity: frame == null ? 0 : 1,
        duration: context.motion(SolarisMotion.base),
        curve: SolarisMotion.standard,
        child: child,
      );
