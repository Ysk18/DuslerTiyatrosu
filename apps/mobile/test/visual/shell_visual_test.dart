@Tags(['visual'])
library;

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/connection.dart';
import 'package:solaris/app/launch_screen.dart';
import 'package:solaris/app/not_found_screen.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/theme/solaris_theme.dart';

import 'visual_harness.dart';

/// Home as the shell draws it (M-HOME-01.everything-present): the brand app bar with the bell,
/// the bottom nav, and the foundation's components in Home's order.
Widget _home({ConnectionMonitor? connection, int tab = 0}) {
  final router = GoRouter(
    routes: [
      GoRoute(
        path: '/',
        builder: (context, state) => Scaffold(
          bottomNavigationBar: BottomNav(
            currentIndex: tab,
            onSelect: (_) {},
            roomsUnread: 2,
          ),
          body: SolarisScaffold(
            id: 'M-HOME-01',
            appBar: SolarisAppBar(
              brand: true,
              actions: [
                Bell(id: 'M-HOME-01.bell', unread: 3, onPressed: () {}),
              ],
            ),
            padding: SolarisScaffold.bleed,
            body: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Gutter(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      Text(
                        'SAT 14 NOV · ISTANBUL',
                        style: context.type.monoS.copyWith(
                          color: context.colors.textSecondary,
                        ),
                      ),
                      const SizedBox(height: 4),
                      DisplayText(
                        'Welcome back, Ece',
                        style: context.type.displayL,
                      ),
                      const SizedBox(height: SolarisSpacing.s4),
                      const TicketCard(
                        eyebrow: 'Tomorrow · Film Event',
                        title: 'Kairo · 4K',
                        venue: 'Kadıköy Sineması, Hall 1',
                        weekday: 'Sun',
                        day: '15',
                        time: '21:00',
                      ),
                      const SizedBox(height: SolarisSpacing.s6),
                      DisplayText('Movie Nights', style: context.type.displayM),
                      const SizedBox(height: SolarisSpacing.s3),
                      NightCard(
                        nightId: 'n1',
                        state: NightCardState.voting,
                        eyebrow: 'Vote now · closes Thu 23:00',
                        title: 'Sunday double feature?',
                        details: 'Slow Cinema Club · 6 of 7 voted',
                        compact: true,
                        primaryAction: Button.primary(
                          label: 'Vote',
                          onPressed: () {},
                        ),
                      ),
                      const SizedBox(height: SolarisSpacing.s6),
                      DisplayText('Film twins', style: context.type.displayM),
                      const SizedBox(height: SolarisSpacing.s3),
                      for (final (name, percent) in const [
                        ('Deniz Aydın', 87),
                        ('Zeynep Arslan', 76),
                      ])
                        Padding(
                          padding: const EdgeInsets.only(
                            bottom: SolarisSpacing.s2,
                          ),
                          child: Row(
                            children: [
                              Expanded(
                                child: UserChip(
                                  username: name.split(' ').first.toLowerCase(),
                                  displayName: name,
                                ),
                              ),
                              MatchBadge(percent: percent),
                            ],
                          ),
                        ),
                      const SizedBox(height: SolarisSpacing.s4),
                    ],
                  ),
                ),
                const Shelf(
                  title: 'For you',
                  trailingText: 'Not watched yet',
                  children: [
                    PosterCard(
                      filmId: 1,
                      title: 'Cure',
                      caption: true,
                      overlayLabel: 'For you 4.6★',
                    ),
                    PosterCard(
                      filmId: 2,
                      title: 'Close-Up',
                      caption: true,
                      overlayLabel: 'For you 4.5★',
                    ),
                    PosterCard(
                      filmId: 3,
                      title: 'Yi Yi',
                      caption: true,
                      overlayLabel: 'For you 4.5★',
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
      ),
    ],
  );
  final app = Router.withConfig(config: router);
  return AppScope(
    session: SessionController(MemoryTokenStore()),
    api: SolarisApi(Dio()),
    connection: connection,
    child: app,
  );
}

void main() {
  for (final MapEntry(key: label, value: size) in phoneSizes.entries) {
    testWidgets('shell: Home with app bar and bottom nav at $label', (
      tester,
    ) async {
      await shoot(tester, _home(), 'shell-home-$label', size: size);
    });

    testWidgets('shell: offline banner at $label', (tester) async {
      final monitor = ConnectionMonitor()..reportOffline();
      addTearDown(monitor.dispose);
      await shoot(
        tester,
        _home(connection: monitor),
        'shell-offline-$label',
        size: size,
      );
    });

    testWidgets('system: splash at $label', (tester) async {
      await shoot(
        tester,
        const LaunchScreen(),
        'system-splash-$label',
        size: size,
      );
    });

    testWidgets('system: not found at $label', (tester) async {
      await shoot(
        tester,
        const NotFoundScreen(),
        'system-not-found-$label',
        size: size,
      );
    });
  }
}
