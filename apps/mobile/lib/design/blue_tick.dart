import 'dart:async';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../api/generated/admin/models/account_type.dart';
import '../theme/solaris_theme.dart';
import 'blue_tick_sheet.dart';
import 'ids.dart';

/// An account type as a header, a row or the tick's sheet names it ("Film club").
String accountTypeName(AccountType type) => switch (type) {
  AccountType.filmClub => 'Film club',
  AccountType.independentCinema => 'Independent cinema',
  AccountType.festival => 'Festival',
  AccountType.critic => 'Critic',
};

/// What the tick says it is: "Verified film club", or "Verified account" without a type
/// (BG-SOC-01; the design's tooltip and the M-VERIFIED-05 title).
String verifiedAs(AccountType? type) =>
    'Verified ${type == null ? 'account' : accountTypeName(type).toLowerCase()}';

/// C-BLUE-TICK: the verified mark, right after a name with a 4 dp gap. Sizes by place
/// (handbook): 14 in chat, 16 in lists, 20 in app bars, 26 on profiles; [onPoster] puts it on a
/// dark disc. A distinct shape, never colour alone; screen readers hear "Verified". A tap
/// explains it: [explainFor] opens the blue tick sheet (M-VERIFIED-05) for that username, or
/// [onTap] does what the screen wants. A tappable tick is 48 dp wide and a little taller than
/// itself, so the line it sits in (an app bar title, a chat name) keeps its height.
/// [accountType], when the answer carries it, names the type: screen readers hear "Verified
/// film club" and the sheet's title follows it (BG-SOC-01, BG-PROF-02).
class BlueTick extends StatelessWidget {
  const BlueTick({
    super.key,
    this.id,
    this.size = 16,
    this.onPoster = false,
    this.onTap,
    this.explainFor,
    this.accountType,
  });

  final String? id;
  final double size;
  final bool onPoster;
  final VoidCallback? onTap;

  /// The verified account's username: a tap opens M-VERIFIED-05 about it.
  final String? explainFor;

  /// The verified account's type; `null` reads as "Verified".
  final AccountType? accountType;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final explained = explainFor;
    final onTap =
        this.onTap ??
        (explained == null
            ? null
            : () => unawaited(
                showBlueTickSheet(
                  context,
                  username: explained,
                  accountType: accountType,
                ),
              ));
    Widget tick = Icon(
      Symbols.verified_rounded,
      size: size,
      fill: 1,
      color: colors.verifiedTick,
    );
    if (onPoster) {
      tick = Container(
        padding: const EdgeInsets.all(3),
        decoration: BoxDecoration(
          color: colors.surface0.withValues(alpha: 0.82),
          shape: BoxShape.circle,
        ),
        child: tick,
      );
    }
    final mark = Semantics(
      label: accountType == null ? 'Verified' : verifiedAs(accountType),
      image: onTap == null,
      button: onTap != null,
      excludeSemantics: true,
      onTap: onTap,
      child: tick,
    );
    return withTestId(
      id,
      onTap == null
          ? mark
          : GestureDetector(
              behavior: HitTestBehavior.opaque,
              onTap: onTap,
              child: ConstrainedBox(
                constraints: BoxConstraints(
                  minWidth: SolarisSize.touchMin,
                  minHeight: size + 8,
                ),
                child: Center(child: mark),
              ),
            ),
    );
  }
}
