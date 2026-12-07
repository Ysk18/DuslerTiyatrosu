import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/moderation/models/content_kind.dart';
import '../../api/generated/moderation/models/content_ref.dart';
import '../../api/generated/moderation/models/new_report.dart';
import '../../api/generated/moderation/models/report_reason.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../auth/auth_parts.dart'
    show Countdown, SubmitButton, formatWait, sentence;
import 'block_sheet.dart';
import 'safety_parts.dart';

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
  final outcome = await showModalBottomSheet<_Outcome>(
    context: context,
    isScrollControlled: true,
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
  final _wait = Countdown();
  ReportReason? _reason;
  _Step _step = _Step.form;
  bool _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _wait.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _comment.dispose();
    _wait.dispose();
    super.dispose();
  }

  Future<void> _send() async {
    final reason = _reason;
    if (reason == null || _busy || _wait.running) return;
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
            _wait.start(failure.retryAfter ?? const Duration(seconds: 60));
          case ApiError(status: 422):
            _error = sentence(failure.message);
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
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    final waiting = _wait.running;
    return SafetySheet(
      id: _id,
      title: widget.target.title,
      subtitle: widget.target.subtitle,
      children: [
        RadioGroup<ReportReason>(
          groupValue: _reason,
          onChanged: (reason) {
            if (!_busy) setState(() => _reason = reason);
          },
          child: Column(
            children: [
              for (final reason in ReportReason.values)
                TestId(
                  '$_id.reason.${_key(reason)}',
                  child: RadioListTile<ReportReason>(
                    value: reason,
                    enabled: !_busy,
                    contentPadding: EdgeInsets.zero,
                    title: Text(_label(reason)),
                  ),
                ),
            ],
          ),
        ),
        TestId(
          '$_id.comment',
          child: TextField(
            controller: _comment,
            enabled: !_busy,
            // Flutter counts grapheme clusters here, the API counts characters (`chars()`), so a
            // note full of combined emoji can pass this counter and still get the API's `422`,
            // and `_send` then shows the API's sentence.
            maxLength: reportCommentLimit,
            minLines: 2,
            maxLines: 4,
            textCapitalization: TextCapitalization.sentences,
            decoration: const InputDecoration(
              labelText: 'Add details (optional)',
              hintText: 'What happened? Moderators read this.',
            ),
            buildCounter:
                (
                  context, {
                  required currentLength,
                  required isFocused,
                  required maxLength,
                }) => Text(
                  '$currentLength / $maxLength',
                  // Announced when 50 characters are left (the design's note on B3).
                  semanticsLabel: maxLength! - currentLength <= 50
                      ? '${maxLength - currentLength} characters left'
                      : null,
                ),
          ),
        ),
        if (_reason == null)
          Row(
            children: [
              Icon(
                Icons.info_outline,
                size: SolarisSpacing.s4,
                color: palette.textSecondary,
              ),
              const SizedBox(width: SolarisSpacing.s2),
              Text(
                'Choose a reason to send.',
                style: text.bodySmall?.copyWith(color: palette.textSecondary),
              ),
            ],
          ),
        if (_error != null)
          TestId(
            '$_id.error',
            child: Text(
              _error!,
              style: text.bodyMedium?.copyWith(color: palette.dangerText),
            ),
          ),
        SubmitButton(
          id: '$_id.send',
          label: waiting
              ? 'Try again in ${formatWait(_wait.remaining)}'
              : _busy
              ? 'Sending'
              : 'Send report',
          busy: _busy,
          onPressed: _reason == null || waiting ? null : _send,
        ),
      ],
    );
  }

  /// M-SAFETY-02.thanks.
  Widget _thanks() {
    final author = widget.target.author;
    return SafetySheet(
      id: '$_id.thanks',
      icon: Icons.check_circle,
      iconColor: context.palette.successText,
      title: 'Thanks for reporting',
      text: "Moderators will review it. They won't know it was you.",
      children: [
        if (widget.target.canAlsoBlock && author != null)
          SubmitButton(
            id: '$_id.also-block',
            label: 'Also block @${author.username}',
            icon: Icons.block,
            destructive: true,
            onPressed: () => _close(_Outcome.alsoBlock),
          ),
        SubmitButton(
          id: '$_id.done',
          label: 'Done',
          onPressed: () => _close(_Outcome.sent),
        ),
      ],
    );
  }

  /// M-SAFETY-02.report-content-no-longer-available.
  Widget _gone() => SafetySheet(
    id: '$_id.report-content-no-longer-available',
    icon: Icons.hide_source,
    title: 'This content is no longer available',
    text:
        "It may have been removed already, so there's nothing left to report.",
    children: [
      SheetButton(
        id: '$_id.close',
        label: 'Close',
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
