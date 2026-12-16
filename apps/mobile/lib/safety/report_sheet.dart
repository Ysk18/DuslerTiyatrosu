import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../api/generated/moderation/models/content_kind.dart';
import '../api/generated/moderation/models/content_ref.dart';
import '../api/generated/moderation/models/new_report.dart';
import '../api/generated/moderation/models/report_reason.dart';
import '../app/app_scope.dart';
import '../app/screen_ids.dart';
import '../core/api/api_error.dart';
import '../core/test_id.dart';
import '../design/bottom_sheet.dart';
import '../design/button.dart';
import '../design/text_field.dart';
import '../theme/solaris_theme.dart';
import 'block_sheet.dart';

const _id = ScreenIds.reportSheet;

/// The most a report's note may hold (`NewReport.comment`).
const reportCommentLimit = 500;

/// Who wrote what is reported: "Also block @{username}" blocks them.
typedef ReportAuthor = ({String id, String username});

/// What a report is about: the moderation `ContentRef` plus what the sheet shows. Build it with
/// the constructor for the kind; [id] is the owning area's own id (a user id for a user).
class ReportTarget {
  const ReportTarget._(
    this.kind,
    this.id,
    this.title,
    this.subtitle,
    this.author,
  );

  /// "Report @{username}" from a cinema, a profile or a conversation.
  factory ReportTarget.user({
    required String id,
    required String username,
    String? subtitle,
  }) => ReportTarget._(ContentKind.user, id, 'Report @$username', subtitle, (
    id: id,
    username: username,
  ));

  factory ReportTarget.review({
    required String id,
    String? subtitle,
    ReportAuthor? author,
  }) =>
      ReportTarget._(ContentKind.review, id, 'Report review', subtitle, author);

  factory ReportTarget.list({
    required String id,
    String? subtitle,
    ReportAuthor? author,
  }) => ReportTarget._(ContentKind.list, id, 'Report list', subtitle, author);

  factory ReportTarget.message({
    required String id,
    String? subtitle,
    ReportAuthor? author,
  }) => ReportTarget._(
    ContentKind.message,
    id,
    'Report message',
    subtitle,
    author,
  );

  /// Rooms, Movie Nights and Film Events can be reported, not blocked.
  factory ReportTarget.room({required String id, String? subtitle}) =>
      ReportTarget._(ContentKind.room, id, 'Report room', subtitle, null);

  factory ReportTarget.movieNight({required String id, String? subtitle}) =>
      ReportTarget._(
        ContentKind.movieNight,
        id,
        'Report Movie Night',
        subtitle,
        null,
      );

  factory ReportTarget.filmEvent({required String id, String? subtitle}) =>
      ReportTarget._(
        ContentKind.filmEvent,
        id,
        'Report Film Event',
        subtitle,
        null,
      );

  final ContentKind kind;
  final String id;

  /// The sheet's title, also the menu item ("Report review").
  final String title;

  /// The target line under the title ("Review by @mertkareler on Past Lives").
  final String? subtitle;
  final ReportAuthor? author;

  /// "Also block" after the report: only for what a user wrote, never for rooms, Movie Nights or
  /// Film Events.
  bool get canAlsoBlock =>
      author != null &&
      const {
        ContentKind.user,
        ContentKind.review,
        ContentKind.list,
        ContentKind.message,
      }.contains(kind);
}

/// How a report sheet ended.
enum ReportResult {
  sent,

  /// Sent, and the author is blocked too: leave their content like after a block.
  sentAndBlocked,

  /// The target is gone or hidden; the sheet said "This content is no longer available".
  notFound,
  cancelled,
}

/// M-SAFETY-02 Report sheet (FR-02.8): a reason (required), an optional note of at most 500
/// characters, `POST /api/reports`, then "Thanks for reporting" with "Also block @{username}"
/// where [ReportTarget.canAlsoBlock]. A target that is gone or hidden (`404`) gets
/// `.report-content-no-longer-available`, the same words whatever the reason.
Future<ReportResult> showReportSheet(
  BuildContext context,
  ReportTarget target,
) async {
  final outcome = await showSolarisSheet<_Outcome>(
    context: context,
    // A swipe would close it past PopScope while the request runs; Cancel and back still work.
    enableDrag: false,
    builder: (context) => _ReportSheet(target: target),
  );
  switch (outcome) {
    case _Outcome.sent:
      return ReportResult.sent;
    case _Outcome.notFound:
      return ReportResult.notFound;
    case _Outcome.alsoBlock:
      final author = target.author!;
      if (!context.mounted) return ReportResult.sent;
      final blocked = await showBlockSheet(
        context,
        userId: author.id,
        username: author.username,
      );
      return switch (blocked) {
        BlockResult.blocked => ReportResult.sentAndBlocked,
        BlockResult.notFound => ReportResult.notFound,
        BlockResult.cancelled => ReportResult.sent,
      };
    case _Outcome.cancelled || null:
      return ReportResult.cancelled;
  }
}

/// "Capital first, full stop at the end" for a message from the API.
String _sentence(String message) {
  final trimmed = message.trim();
  if (trimmed.isEmpty) return trimmed;
  final capital = trimmed[0].toUpperCase() + trimmed.substring(1);
  return RegExp(r'[.!?]$').hasMatch(capital) ? capital : '$capital.';
}

enum _Outcome { sent, alsoBlock, notFound, cancelled }

enum _Step { form, thanks, gone }

class _ReportSheet extends StatefulWidget {
  const _ReportSheet({required this.target});

  final ReportTarget target;

  @override
  State<_ReportSheet> createState() => _ReportSheetState();
}

class _ReportSheetState extends State<_ReportSheet> {
  final _comment = TextEditingController();
  ReportReason? _reason;
  _Step _step = _Step.form;
  bool _busy = false;
  String? _error;
  DateTime? _waitUntil;

  @override
  void dispose() {
    _comment.dispose();
    super.dispose();
  }

  Future<void> _send() async {
    final reason = _reason;
    if (reason == null || _busy) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    final note = _comment.text.trim();
    try {
      await AppScope.of(context).api.moderation.report(
        body: NewReport(
          target: ContentRef(id: widget.target.id, kind: widget.target.kind),
          reason: reason,
          comment: note.isEmpty ? null : note,
        ),
      );
      if (mounted) {
        setState(() {
          _busy = false;
          _step = _Step.thanks;
        });
      }
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _busy = false;
        switch (failure) {
          case ApiError(status: 404):
            _step = _Step.gone;
          case ApiError(code: 'rate_limited'):
            _waitUntil = DateTime.now().add(
              failure.retryAfter ?? const Duration(seconds: 60),
            );
          case ApiError(status: 422):
            _error = _sentence(failure.message);
          default:
            _error = "Couldn't send. Try again.";
        }
      });
    }
  }

  void _close(_Outcome outcome) => Navigator.of(context).pop(outcome);

  @override
  Widget build(BuildContext context) => PopScope(
    canPop: !_busy,
    child: switch (_step) {
      _Step.form => _form(),
      _Step.thanks => _thanks(),
      _Step.gone => _gone(),
    },
  );

  Widget _form() {
    final colors = context.colors;
    final type = context.type;
    return SolarisBottomSheet(
      id: _id,
      title: widget.target.title,
      text: widget.target.subtitle,
      showClose: true,
      onClose: _busy ? null : () => _close(_Outcome.cancelled),
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          RadioGroup<ReportReason>(
            groupValue: _reason,
            onChanged: (reason) {
              if (!_busy) setState(() => _reason = reason);
            },
            child: Column(
              children: [
                for (final reason in ReportReason.values)
                  _ReasonRow(
                    id: '$_id.reason.${_key(reason)}',
                    reason: reason,
                    label: _label(reason),
                    selected: _reason == reason,
                    enabled: !_busy,
                    onTap: () => setState(() => _reason = reason),
                  ),
              ],
            ),
          ),
          const SizedBox(height: SolarisSpacing.s4),
          // Flutter counts grapheme clusters here, the API counts characters (`chars()`), so a
          // note full of combined emoji can pass this counter and still get the API's `422`,
          // and `_send` then shows the API's sentence.
          SolarisTextField(
            id: '$_id.comment',
            label: 'Add details (optional)',
            hint: 'What happened? Moderators read this.',
            controller: _comment,
            kind: TextFieldKind.multiline,
            enabled: !_busy,
            maxLength: reportCommentLimit,
            alwaysShowCounter: true,
            minLines: 2,
            maxLines: 4,
            textCapitalization: TextCapitalization.sentences,
          ),
          const SizedBox(height: SolarisSpacing.s3),
          if (_reason == null)
            Row(
              children: [
                Icon(
                  Symbols.info_rounded,
                  size: 16,
                  color: colors.textSecondary,
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Text(
                  'Choose a reason to send.',
                  style: type.labelM.copyWith(
                    color: colors.textSecondary,
                    fontWeight: FontWeight.w400,
                  ),
                ),
              ],
            ),
          if (_error != null)
            TestId(
              '$_id.error',
              child: Text(
                _error!,
                style: type.bodyM.copyWith(color: colors.dangerText),
              ),
            ),
          const SizedBox(height: SolarisSpacing.s4),
          Button.primary(
            id: '$_id.send',
            label: 'Send report',
            loading: _busy,
            loadingLabel: 'Sending',
            rateLimitedUntil: _waitUntil,
            expand: true,
            onPressed: _reason == null ? null : _send,
          ),
        ],
      ),
    );
  }

  /// M-SAFETY-02.thanks.
  Widget _thanks() {
    final author = widget.target.author;
    final colors = context.colors;
    return SolarisBottomSheet(
      id: '$_id.thanks',
      title: 'Thanks for reporting',
      text: "Moderators will review it. They won't know it was you.",
      content: Align(
        alignment: Alignment.centerLeft,
        child: Icon(
          Symbols.check_circle_rounded,
          size: 40,
          fill: 1,
          color: colors.successText,
        ),
      ),
      actions: [
        if (widget.target.canAlsoBlock && author != null)
          Button(
            id: '$_id.also-block',
            label: 'Also block @${author.username}',
            icon: Symbols.block_rounded,
            variant: ButtonVariant.destructive,
            expand: true,
            onPressed: () => _close(_Outcome.alsoBlock),
          ),
        Button.primary(
          id: '$_id.done',
          label: 'Done',
          expand: true,
          onPressed: () => _close(_Outcome.sent),
        ),
      ],
    );
  }

  /// M-SAFETY-02.report-content-no-longer-available.
  Widget _gone() => SolarisBottomSheet(
    id: '$_id.report-content-no-longer-available',
    title: 'This content is no longer available',
    text:
        "It may have been removed already, so there's nothing left to report.",
    actions: [
      Button.secondary(
        id: '$_id.close',
        label: 'Close',
        expand: true,
        onPressed: () => _close(_Outcome.notFound),
      ),
    ],
  );

  static String _key(ReportReason reason) => switch (reason) {
    ReportReason.spam => 'spam',
    ReportReason.harassment => 'harassment',
    ReportReason.hateSpeech => 'hate-speech',
    ReportReason.sexualContent => 'sexual-content',
    ReportReason.spoiler => 'spoiler',
    ReportReason.other => 'other',
  };

  static String _label(ReportReason reason) => switch (reason) {
    ReportReason.spam => 'Spam',
    ReportReason.harassment => 'Harassment',
    ReportReason.hateSpeech => 'Hate speech',
    ReportReason.sexualContent => 'Sexual content',
    ReportReason.spoiler => 'Spoiler',
    ReportReason.other => 'Other',
  };
}

/// One reason: a radio row, `accent.container` when chosen.
class _ReasonRow extends StatelessWidget {
  const _ReasonRow({
    required this.id,
    required this.reason,
    required this.label,
    required this.selected,
    required this.enabled,
    required this.onTap,
  });

  final String id;
  final ReportReason reason;
  final String label;
  final bool selected;
  final bool enabled;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return TestId(
      id,
      child: Material(
        color: selected ? colors.accentContainer : Colors.transparent,
        borderRadius: BorderRadius.circular(SolarisRadius.m),
        child: InkWell(
          borderRadius: BorderRadius.circular(SolarisRadius.m),
          onTap: enabled ? onTap : null,
          child: ConstrainedBox(
            constraints: const BoxConstraints(minHeight: SolarisSize.touchMin),
            child: Row(
              children: [
                Radio<ReportReason>(value: reason, enabled: enabled),
                Expanded(
                  child: Text(
                    label,
                    style: context.type.bodyL.copyWith(
                      color: enabled ? colors.textPrimary : colors.textTertiary,
                    ),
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
