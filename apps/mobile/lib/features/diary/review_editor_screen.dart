import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import 'diary_format.dart';
import 'form_parts.dart';

const _id = ScreenIds.reviewEditor;

/// M-DIARY-02 Review editor: write, change or delete the review of one of the caller's diary
/// entries (FR-08.3), with its spoiler mark; the API screens the text (FR-15.1) and a refusal
/// keeps it here. Leaving with changes asks first (`.discard`). Answers the toast text
/// (`Review saved`, `Review deleted`) through the navigator.
class ReviewEditorScreen extends StatefulWidget {
  const ReviewEditorScreen({super.key, required this.entry});

  final DiaryEntryDto entry;

  @override
  State<ReviewEditorScreen> createState() => _ReviewEditorScreenState();
}

class _ReviewEditorScreenState extends State<ReviewEditorScreen> {
  late final _text = TextEditingController(text: widget.entry.review?.text);
  late bool _spoiler = widget.entry.review?.spoiler ?? false;
  bool _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _text.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  bool get _changed =>
      _text.text != (widget.entry.review?.text ?? '') ||
      _spoiler != (widget.entry.review?.spoiler ?? false);

  Future<void> _save() async {
    if (_text.text.trim().isEmpty) {
      setState(() => _error = 'Write your review first.');
      return;
    }
    if (reviewLength(_text.text) > maxReviewLength) {
      setState(() => _error = reviewTooLong);
      return;
    }
    final profile = AppScope.of(context).api.profile;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await profile.writeReview(
        entryId: widget.entry.id,
        body: ReviewRequest(text: _text.text, spoiler: _spoiler),
      );
      if (mounted) Navigator.of(context).pop('Review saved');
    } on Exception catch (error) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _error = reviewFailureText(error);
      });
    }
  }

  Future<void> _delete() async {
    final profile = AppScope.of(context).api.profile;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await profile.deleteReview(entryId: widget.entry.id);
      if (mounted) Navigator.of(context).pop('Review deleted');
    } on Exception catch (error) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _error = failureText(error, "Couldn't delete the review. Try again.");
      });
    }
  }

  /// "Discard this review?" (copy.md); `true` when the user chose Discard.
  Future<bool> _confirmDiscard() async {
    final discard = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Discard this review?'),
        actions: [
          TestId(
            '$_id.discard-dialog.keep',
            child: TextButton(
              onPressed: () => Navigator.of(context).pop(false),
              child: const Text('Keep writing'),
            ),
          ),
          TestId(
            '$_id.discard-dialog.discard',
            child: TextButton(
              onPressed: () => Navigator.of(context).pop(true),
              child: const Text('Discard'),
            ),
          ),
        ],
      ),
    );
    return discard ?? false;
  }

  Future<void> _close() async {
    if (_changed && !await _confirmDiscard()) return;
    if (mounted) Navigator.of(context).pop();
  }

  @override
  Widget build(BuildContext context) => PopScope(
    canPop: !_changed || _busy,
    onPopInvokedWithResult: (didPop, result) {
      if (!didPop) _close();
    },
    child: FormScreen(
      id: _id,
      title: 'Review of ${widget.entry.film.title}',
      saveLabel: 'Save review',
      busy: _busy,
      error: _error,
      onSave: _save,
      onClose: _close,
      children: [
        ReviewFields(
          idPrefix: _id,
          controller: _text,
          enabled: !_busy,
          spoiler: _spoiler,
          onSpoiler: (value) => setState(() => _spoiler = value),
        ),
        if (widget.entry.review != null) ...[
          const SizedBox(height: SolarisSpacing.s4),
          Align(
            alignment: Alignment.centerLeft,
            child: TestId(
              '$_id.delete',
              child: TextButton.icon(
                onPressed: _busy ? null : _delete,
                icon: const Icon(Icons.delete_outline),
                label: const Text('Delete review'),
              ),
            ),
          ),
        ],
      ],
    ),
  );
}
