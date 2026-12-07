import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/auth/models/me.dart';
import '../../app/app_scope.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// The countries `PATCH /api/users/me/country` accepts (identity `SUPPORTED_COUNTRIES`), Turkey
/// first because it is the default (FR-05.10), then by name.
const countries = <(String, String)>[
  ('TR', 'Turkey'),
  ('DE', 'Germany'),
  ('ES', 'Spain'),
  ('FR', 'France'),
  ('IT', 'Italy'),
  ('NL', 'Netherlands'),
  ('GB', 'United Kingdom'),
  ('US', 'United States'),
];

/// The name of a country code, or the code itself.
String countryName(String code) => countries
    .firstWhere((entry) => entry.$1 == code, orElse: () => (code, code))
    .$2;

/// Reads the caller's account (`GET /api/auth/me`) and keeps it in the session. Returns `null`
/// when it could not be read; a `401` or `403` is already handled by the API layer.
Future<Me?> loadMe(BuildContext context) async {
  final scope = AppScope.of(context);
  try {
    final me = await scope.api.auth.me();
    scope.session.updateMe(me);
    return me;
  } on DioException {
    return null;
  }
}

/// A section title in a settings list ("SIGN-IN", "SESSIONS").
class SettingsSection extends StatelessWidget {
  const SettingsSection(this.title, {super.key});

  final String title;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(
      SolarisSpacing.s4,
      SolarisSpacing.s6,
      SolarisSpacing.s4,
      SolarisSpacing.s2,
    ),
    child: Text(
      title,
      style: Theme.of(context).textTheme.labelSmall
          ?.copyWith(color: context.palette.textTertiary),
    ),
  );
}

/// One settings row: icon, label, value, and what tapping does. [danger] colors it as a
/// destructive action.
class SettingsRow extends StatelessWidget {
  const SettingsRow({
    super.key,
    required this.id,
    required this.icon,
    required this.label,
    this.value,
    this.helper,
    this.onTap,
    this.trailing,
    this.danger = false,
    this.warnValue = false,
    this.enabled,
  });

  final String id;
  final IconData icon;
  final String label;
  final String? value;
  final String? helper;
  final VoidCallback? onTap;
  final Widget? trailing;
  final bool danger;

  /// Shows [value] in the warning color ("Not set · Set a password").
  final bool warnValue;

  /// Whether the row looks active; by default when it has [onTap]. A row whose action is its
  /// [trailing] button passes `true`.
  final bool? enabled;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    final enabled = this.enabled ?? onTap != null;
    final labelColor = !enabled
        ? palette.textTertiary
        : danger
        ? palette.dangerText
        : palette.textPrimary;
    return TestId(
      id,
      child: Semantics(
        button: true,
        enabled: enabled,
        child: InkWell(
          onTap: onTap,
          child: ConstrainedBox(
            constraints: const BoxConstraints(minHeight: SolarisSize.touchMin),
            child: Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s4,
                vertical: SolarisSpacing.s3,
              ),
              child: Row(
                children: [
                  Icon(
                    icon,
                    color: danger ? palette.dangerText : palette.textSecondary,
                  ),
                  const SizedBox(width: SolarisSpacing.s4),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          label,
                          style: text.bodyLarge?.copyWith(color: labelColor),
                        ),
                        if (value != null)
                          Text(
                            value!,
                            style: text.bodyMedium?.copyWith(
                              color: warnValue
                                  ? palette.warningText
                                  : palette.textSecondary,
                            ),
                          ),
                        if (helper != null) ...[
                          const SizedBox(height: SolarisSpacing.s1),
                          Text(
                            helper!,
                            style: text.labelMedium?.copyWith(
                              color: palette.textTertiary,
                            ),
                          ),
                        ],
                      ],
                    ),
                  ),
                  ?trailing,
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// The chevron of a row that opens another screen.
const chevron = Icon(Icons.chevron_right);
