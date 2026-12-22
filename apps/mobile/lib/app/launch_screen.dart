import 'package:flutter/material.dart';

import '../core/test_id.dart';
import '../design/brand.dart';
import '../theme/solaris_theme.dart';
import 'screen_ids.dart';

/// M-SYSTEM-02 Launch screen: shown while the session is restored. The native splash (the disc
/// on `surface.0`) hands over to this: the same disc, then the wordmark and the tagline fade in
/// (300 ms; still under reduced motion).
class LaunchScreen extends StatefulWidget {
  const LaunchScreen({super.key});

  static const id = ScreenIds.launch;

  @override
  State<LaunchScreen> createState() => _LaunchScreenState();
}

class _LaunchScreenState extends State<LaunchScreen> {
  bool _shown = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) setState(() => _shown = true);
    });
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final fade = context.reduceMotion
        ? Duration.zero
        : const Duration(milliseconds: 300);
    return TestId(
      LaunchScreen.id,
      child: Semantics(
        label: 'Solaris is starting',
        child: Scaffold(
          backgroundColor: colors.surface0,
          body: DecoratedBox(
            decoration: BoxDecoration(
              gradient: RadialGradient(
                center: const Alignment(0, -0.24),
                radius: 0.9,
                colors: [
                  const Color(0xFFFFE4C8).withValues(alpha: 0.12),
                  colors.surface0.withValues(alpha: 0),
                ],
              ),
            ),
            child: Center(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  const SolarisLogo(size: 100, ring: true),
                  const SizedBox(height: 18),
                  AnimatedOpacity(
                    opacity: _shown || context.reduceMotion ? 1 : 0,
                    duration: fade,
                    child: Column(
                      children: [
                        SolarisWordmark(
                          style: type.displayXl.copyWith(fontSize: 52),
                          tracking: 0.14,
                        ),
                        const SizedBox(height: SolarisSpacing.s6),
                        Text(
                          'YOUR OWN SMALL CINEMA',
                          style: type.monoS.copyWith(
                            color: colors.textTertiary,
                            letterSpacing: 11 * 0.12,
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
