import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'bell.dart';
import 'ids.dart';

/// One tab of C-BOTTOM-NAV.
class BottomNavTab {
  const BottomNavTab({
    required this.element,
    required this.label,
    required this.icon,
  });

  /// The test id part: `C-BOTTOM-NAV.<element>`.
  final String element;
  final String label;
  final IconData icon;
}

/// C-BOTTOM-NAV: the app's four tabs, Home, Search, Rooms (with the unread badge) and Profile.
/// 72 dp on `surface.1` with a hairline on top; the selected tab has the velvet bar at the top,
/// a filled icon and `text.primary`. Screen readers hear "Home, tab 1 of 4, selected" and
/// "Rooms, 3 unread".
class BottomNav extends StatelessWidget {
  const BottomNav({
    super.key,
    this.id = 'C-BOTTOM-NAV',
    required this.currentIndex,
    required this.onSelect,
    this.roomsUnread = 0,
  });

  static const tabs = [
    BottomNavTab(element: 'home', label: 'Home', icon: Symbols.home_rounded),
    BottomNavTab(
      element: 'search',
      label: 'Search',
      icon: Symbols.search_rounded,
    ),
    BottomNavTab(element: 'rooms', label: 'Rooms', icon: Symbols.forum_rounded),
    BottomNavTab(
      element: 'profile',
      label: 'Profile',
      icon: Symbols.person_rounded,
    ),
  ];

  final String id;
  final int currentIndex;
  final ValueChanged<int> onSelect;
  final int roomsUnread;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      id,
      Container(
        decoration: BoxDecoration(
          color: colors.surface1,
          border: Border(top: BorderSide(color: colors.outlineSubtle)),
        ),
        child: SafeArea(
          top: false,
          child: SizedBox(
            height: SolarisSize.bottomNav,
            child: Row(
              children: [
                for (var i = 0; i < tabs.length; i++)
                  Expanded(
                    child: _Tab(
                      id: '$id.${tabs[i].element}',
                      tab: tabs[i],
                      index: i,
                      selected: i == currentIndex,
                      badge: tabs[i].element == 'rooms' ? roomsUnread : 0,
                      onTap: () => onSelect(i),
                    ),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _Tab extends StatelessWidget {
  const _Tab({
    required this.id,
    required this.tab,
    required this.index,
    required this.selected,
    required this.badge,
    required this.onTap,
  });

  final String id;
  final BottomNavTab tab;
  final int index;
  final bool selected;
  final int badge;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final color = selected ? colors.textPrimary : colors.textTertiary;
    final label = badge > 0
        ? '${tab.label}, ${badgeCount(badge)} unread'
        : tab.label;
    return withTestId(
      id,
      Semantics(
        button: true,
        selected: selected,
        label: label,
        hint: 'Tab ${index + 1} of ${BottomNav.tabs.length}',
        excludeSemantics: true,
        onTap: onTap,
        child: InkWell(
          onTap: onTap,
          child: Stack(
            alignment: Alignment.topCenter,
            children: [
              AnimatedOpacity(
                opacity: selected ? 1 : 0,
                duration: context.motion(SolarisMotion.fast),
                child: Container(
                  width: 28,
                  height: 3,
                  decoration: BoxDecoration(
                    color: colors.accentFill,
                    borderRadius: const BorderRadius.vertical(
                      bottom: Radius.circular(3),
                    ),
                  ),
                ),
              ),
              Center(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Stack(
                      clipBehavior: Clip.none,
                      children: [
                        Icon(
                          tab.icon,
                          size: 24,
                          fill: selected ? 1 : 0,
                          color: color,
                        ),
                        if (badge > 0)
                          Positioned(
                            top: -5,
                            left: 15,
                            child: CountBadge(count: badge),
                          ),
                      ],
                    ),
                    const SizedBox(height: SolarisSpacing.s1),
                    Text(
                      tab.label,
                      style: context.type.labelM.copyWith(color: color),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
