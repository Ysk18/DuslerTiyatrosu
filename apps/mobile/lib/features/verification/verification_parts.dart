import 'package:flutter/material.dart';

import '../../app/screen_ids.dart';
import '../../api/generated/solaris_api.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// The four kinds of account (FR-03.1) with the design's texts, and their test id names.
const accountTypes = <(AccountType, String, String, String)>[
  (
    AccountType.filmClub,
    'film-club',
    'Film club',
    'Student and community clubs that screen and discuss films.',
  ),
  (
    AccountType.independentCinema,
    'independent-cinema',
    'Independent cinema',
    'Cinemas and screening venues with their own programme.',
  ),
  (
    AccountType.festival,
    'festival',
    'Festival',
    'Film festivals and their programming teams.',
  ),
  (
    AccountType.critic,
    'critic',
    'Critic',
    'Critics who publish reviews in print, online or on air.',
  ),
];

String accountTypeLabel(AccountType type) =>
    accountTypes.firstWhere((entry) => entry.$1 == type).$3;

const _months = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec',
];

/// "13 Nov 2026", in UTC like the web page, so a date never shifts by a day.
String shortDate(DateTime time) {
  final utc = time.toUtc();
  return '${utc.day} ${_months[utc.month - 1]} ${utc.year}';
}

/// "VERIFIED ACCOUNT" above the headings.
class Eyebrow extends StatelessWidget {
  const Eyebrow({super.key});

  @override
  Widget build(BuildContext context) => Text(
    'VERIFIED ACCOUNT',
    style: Theme.of(context).textTheme.labelSmall
        ?.copyWith(color: context.palette.accentText),
  );
}

typedef _Look = ({
  String eyebrow,
  String title,
  String note,
  IconData icon,
  Color Function(SolarisPalette) fill,
  Color Function(SolarisPalette) ink,
});

_Look _look(VerificationStatus status) => switch (status) {
  VerificationStatus.pending => (
    eyebrow: 'PENDING',
    title: 'Application sent',
    note: "We'll let you know when it's reviewed. Solaris works as usual in the meantime.",
    icon: Icons.schedule,
    fill: (p) => p.warningContainer,
    ink: (p) => p.warningText,
  ),
  VerificationStatus.approved => (
    eyebrow: 'VERIFIED',
    title: "You're verified",
    note: 'Your blue tick now shows next to your name everywhere on Solaris, and you can create public rooms.',
    icon: Icons.verified,
    fill: (p) => p.verifiedContainer,
    ink: (p) => p.verifiedText,
  ),
  VerificationStatus.rejected => (
    eyebrow: 'NOT APPROVED',
    title: 'Not approved this time',
    note: "Thanks for applying. The team couldn't confirm the account from what was sent.",
    icon: Icons.info_outline,
    fill: (p) => p.surface1,
    ink: (p) => p.textSecondary,
  ),
  VerificationStatus.revoked => (
    eyebrow: 'TICK REMOVED',
    title: 'Your blue tick was removed',
    note: "Your account isn't verified any more, so you can't create new public rooms. Private rooms work as before.",
    icon: Icons.remove_moderator_outlined,
    fill: (p) => p.surface1,
    ink: (p) => p.textSecondary,
  ),
};

/// The lines a status shows (M-VERIFIED-04): the answers while pending, the reason after a no
/// or a removed tick (ticks removed before reasons were kept have none).
List<(String, String)> _lines(MyApplication app) => switch (app.status) {
  VerificationStatus.pending => [
    ('TYPE', accountTypeLabel(app.accountType)),
    ('DESCRIPTION', app.description),
    ('LINK', app.link),
    ('SENT', shortDate(app.createdAt)),
  ],
  VerificationStatus.approved => [('TYPE', accountTypeLabel(app.accountType))],
  VerificationStatus.rejected => [
    if (app.rejectionReason case final reason?) ('REASON', reason),
  ],
  VerificationStatus.revoked => [
    if (app.revocationReason case final reason?) ('REASON', reason),
  ],
};

/// The status card's test id suffix: the design's state names (M-VERIFIED-04).
String _state(VerificationStatus status) => switch (status) {
  VerificationStatus.pending => 'pending',
  VerificationStatus.approved => 'approved',
  VerificationStatus.rejected => 'not-approved',
  VerificationStatus.revoked => 'tick-removed',
};

/// The status card. [compact] is the card above the form when applying again: the eyebrow
/// with the decision date, the title and the reason (M-VERIFIED-03 previous answers kept).
class StatusCard extends StatelessWidget {
  const StatusCard({super.key, required this.app, this.compact = false});

  final MyApplication app;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    final look = _look(app.status);
    final ink = look.ink(palette);
    final lines = compact
        ? _lines(app).where((line) => line.$1 == 'REASON').toList()
        : _lines(app);
    final screen = compact ? ScreenIds.verifiedForm : ScreenIds.verifiedStatus;
    final card = Container(
      padding: const EdgeInsets.all(SolarisSpacing.s4),
      decoration: BoxDecoration(
        color: look.fill(palette),
        borderRadius: BorderRadius.circular(SolarisRadius.m),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(look.icon, color: ink, size: SolarisSpacing.s4),
              const SizedBox(width: SolarisSpacing.s2),
              Text(
                compact
                    ? '${look.eyebrow} · ${shortDate(app.revokedAt ?? app.decidedAt ?? app.createdAt)}'
                    : look.eyebrow,
                style: text.labelSmall?.copyWith(color: ink),
              ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Semantics(
            header: true,
            child: Text(
              look.title,
              style: (compact ? text.titleMedium : text.titleLarge)?.copyWith(
                color: palette.textPrimary,
              ),
            ),
          ),
          for (final (key, value) in lines) ...[
            const SizedBox(height: SolarisSpacing.s3),
            Text(
              key,
              style: text.labelSmall?.copyWith(color: palette.textSecondary),
            ),
            // The link is text: admins open it, the app never does.
            if (key == 'REASON')
              TestId(
                '$screen.reason',
                child: Text(
                  value,
                  style: text.bodyMedium?.copyWith(color: palette.textPrimary),
                ),
              )
            else
              Text(
                value,
                style: text.bodyMedium?.copyWith(color: palette.textPrimary),
              ),
          ],
          if (!compact) ...[
            const SizedBox(height: SolarisSpacing.s3),
            Text(
              look.note,
              style: text.bodyMedium?.copyWith(color: palette.textSecondary),
            ),
          ],
        ],
      ),
    );
    return TestId('$screen.${_state(app.status)}', child: card);
  }
}

/// A line with a check or a dash, for the intro's lists.
class Point extends StatelessWidget {
  const Point(this.text, {super.key, required this.yes});

  final String text;
  final bool yes;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Padding(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s2),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          ExcludeSemantics(
            child: Icon(
              yes ? Icons.check : Icons.remove,
              size: SolarisSpacing.s5,
              color: yes ? palette.successText : palette.textTertiary,
            ),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          Expanded(
            child: Text(
              text,
              style: Theme.of(context).textTheme.bodyMedium
                  ?.copyWith(color: palette.textSecondary),
            ),
          ),
        ],
      ),
    );
  }
}

/// A section title on the intro and the form.
class SectionTitle extends StatelessWidget {
  const SectionTitle(this.text, {super.key});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(
      top: SolarisSpacing.s6,
      bottom: SolarisSpacing.s3,
    ),
    child: Semantics(
      header: true,
      child: Text(text, style: Theme.of(context).textTheme.titleMedium),
    ),
  );
}

/// One account type as a selectable card; [id] is its test id.
class TypeCard extends StatelessWidget {
  const TypeCard({
    super.key,
    required this.id,
    required this.label,
    required this.description,
    required this.selected,
    required this.onTap,
  });

  final String id;
  final String label;
  final String description;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    return TestId(
      id,
      child: Semantics(
        inMutuallyExclusiveGroup: true,
        checked: selected,
        button: true,
        child: Material(
          color: selected ? palette.accentContainer : palette.surface1,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            side: BorderSide(
              color: selected ? palette.accentText : palette.outlineStrong,
              width: selected ? 2 : 1,
            ),
          ),
          child: InkWell(
            onTap: onTap,
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            child: Padding(
              padding: const EdgeInsets.all(SolarisSpacing.s3),
              child: Row(
                children: [
                  Icon(
                    selected
                        ? Icons.radio_button_checked
                        : Icons.radio_button_unchecked,
                    color: selected ? palette.accentText : palette.textTertiary,
                  ),
                  const SizedBox(width: SolarisSpacing.s3),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(label, style: text.titleSmall),
                        Text(
                          description,
                          style: text.bodySmall?.copyWith(
                            color: palette.textSecondary,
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
