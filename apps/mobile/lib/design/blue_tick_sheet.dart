import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../api/generated/admin/models/account_type.dart';
import '../app/paths.dart';
import '../app/screen_ids.dart';
import '../core/test_id.dart';
import '../theme/solaris_theme.dart';
import 'blue_tick.dart';
import 'bottom_sheet.dart';
import 'button.dart';
import 'user_chip.dart';

/// M-VERIFIED-05 · the blue tick sheet (FR-03.4): what the tick on [username] means, the
/// account, View cinema and "What is the blue tick?" (the intro). The title follows the
/// [accountType] when the answer carries it ("Verified film club", BG-SOC-01), else "Verified
/// account". `BlueTick(explainFor: username)` opens it where a tick is tapped (chat, cinema,
/// twins).
Future<void> showBlueTickSheet(
  BuildContext context, {
  required String username,
  AccountType? accountType,
}) {
  const id = ScreenIds.blueTickSheet;
  return showSolarisSheet<void>(
    context: context,
    builder: (sheet) {
      final colors = sheet.colors;
      return TestId(
        id,
        child: SolarisBottomSheet(
          content: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                children: [
                  Container(
                    width: 56,
                    height: 56,
                    decoration: BoxDecoration(
                      shape: BoxShape.circle,
                      color: colors.verifiedContainer,
                    ),
                    alignment: Alignment.center,
                    child: const BlueTick(size: 32),
                  ),
                  const SizedBox(width: SolarisSpacing.s3),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        DisplayText(
                          verifiedAs(accountType),
                          style: sheet.type.displayM,
                        ),
                        Text(
                          'This account was verified by the Solaris team.',
                          style: sheet.type.bodyM.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
              const SizedBox(height: SolarisSpacing.s4),
              Container(
                padding: const EdgeInsets.all(SolarisSpacing.s3),
                decoration: BoxDecoration(
                  color: colors.surface1,
                  borderRadius: BorderRadius.circular(SolarisRadius.m),
                ),
                child: Row(
                  children: [
                    Avatar(name: username, size: 40),
                    const SizedBox(width: SolarisSpacing.s3),
                    Flexible(
                      child: Text(
                        username,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: sheet.type.titleM,
                      ),
                    ),
                    const SizedBox(width: SolarisSpacing.s1),
                    BlueTick(size: 16, accountType: accountType),
                  ],
                ),
              ),
            ],
          ),
          actions: [
            Button.secondary(
              id: '$id.view-cinema',
              label: 'View cinema',
              expand: true,
              onPressed: () {
                Navigator.of(sheet).pop();
                unawaited(context.push(Paths.cinema(username)));
              },
            ),
            TestId(
              '$id.what-is-it',
              child: TextButton(
                onPressed: () {
                  Navigator.of(sheet).pop();
                  unawaited(context.push(Paths.verified));
                },
                style: TextButton.styleFrom(
                  foregroundColor: colors.accentText,
                  textStyle: sheet.type.labelL,
                  minimumSize: const Size.fromHeight(SolarisSize.touchMin),
                ),
                child: const Text('What is the blue tick?'),
              ),
            ),
          ],
        ),
      );
    },
  );
}
