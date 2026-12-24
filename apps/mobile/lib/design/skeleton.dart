import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// The shapes of C-SKELETON.
enum SkeletonShape { poster, row, line }

/// C-SKELETON: loading in the target layout. Blocks are `surface.2` with a shimmer that stops
/// under reduced motion (flat blocks). Screen readers hear "Loading" once for the group.
class Skeleton extends StatefulWidget {
  const Skeleton({
    super.key,
    this.id,
    this.shape = SkeletonShape.line,
    this.width,
    this.height,
  });

  /// A poster of [width] (2:3).
  const Skeleton.poster({
    super.key,
    this.id,
    this.width = SolarisSize.posterSWidth,
  }) : shape = SkeletonShape.poster,
       height = null;

  /// A list row: avatar and two lines.
  const Skeleton.row({super.key, this.id})
    : shape = SkeletonShape.row,
      width = null,
      height = null;

  final String? id;
  final SkeletonShape shape;
  final double? width;
  final double? height;

  @override
  State<Skeleton> createState() => _SkeletonState();
}

class _SkeletonState extends State<Skeleton>
    with SingleTickerProviderStateMixin {
  late final AnimationController _shimmer = AnimationController(
    vsync: this,
    duration: const Duration(milliseconds: 1400),
  );

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (context.reduceMotion) {
      _shimmer.stop();
    } else if (!_shimmer.isAnimating) {
      _shimmer.repeat();
    }
  }

  @override
  void dispose() {
    _shimmer.dispose();
    super.dispose();
  }

  Widget _block(
    double? width,
    double height, {
    double? radius,
    bool circle = false,
  }) {
    final colors = context.colors;
    return AnimatedBuilder(
      animation: _shimmer,
      builder: (context, _) {
        final t = _shimmer.value * 3 - 1;
        return Container(
          width: width,
          height: height,
          decoration: BoxDecoration(
            shape: circle ? BoxShape.circle : BoxShape.rectangle,
            borderRadius: circle
                ? null
                : BorderRadius.circular(radius ?? SolarisRadius.xs),
            gradient: context.reduceMotion
                ? null
                : LinearGradient(
                    begin: Alignment(t - 1, 0),
                    end: Alignment(t + 1, 0),
                    colors: [colors.surface2, colors.surface3, colors.surface2],
                  ),
            color: context.reduceMotion ? colors.surface2 : null,
          ),
        );
      },
    );
  }

  @override
  Widget build(BuildContext context) {
    final Widget shape = switch (widget.shape) {
      SkeletonShape.poster => _block(
        widget.width,
        (widget.width ?? SolarisSize.posterSWidth) / SolarisSize.posterRatio,
        radius: SolarisRadius.poster,
      ),
      SkeletonShape.line => _block(widget.width, widget.height ?? 12),
      SkeletonShape.row => Padding(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
        child: Row(
          children: [
            _block(SolarisSize.avatarM, SolarisSize.avatarM, circle: true),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  FractionallySizedBox(
                    widthFactor: 0.7,
                    child: _block(null, 14),
                  ),
                  const SizedBox(height: SolarisSpacing.s2),
                  FractionallySizedBox(
                    widthFactor: 0.45,
                    child: _block(null, 12),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    };
    return withTestId(
      widget.id,
      Semantics(label: 'Loading', excludeSemantics: true, child: shape),
    );
  }
}
