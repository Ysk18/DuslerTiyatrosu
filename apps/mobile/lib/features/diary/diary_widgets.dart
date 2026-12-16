import 'package:flutter/material.dart';

import '../../core/test_id.dart';

import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// A failure the user should read now, announced to screen readers.
class ErrorLine extends StatelessWidget {
  const ErrorLine({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Semantics(
      liveRegion: true,
      child: Container(
        margin: const EdgeInsets.only(top: SolarisSpacing.s2),
        padding: const EdgeInsets.symmetric(
          horizontal: SolarisSpacing.s3,
          vertical: SolarisSpacing.s2,
        ),
        decoration: BoxDecoration(
          color: palette.dangerContainer,
          borderRadius: BorderRadius.circular(SolarisRadius.s),
        ),
        child: Text(
          text,
          style: Theme.of(context).textTheme.bodyMedium
              ?.copyWith(color: palette.dangerText),
        ),
      ),
    );
  }
}

/// Shows [text] as a short confirmation or failure at the bottom of the screen.
void showToast(BuildContext context, String text) {
  ScaffoldMessenger.maybeOf(context)
    ?..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(text)));
}

/// A review (FR-08.3). A spoiler review stays veiled until the reader chooses to show it, like
/// the web's `ReviewText`; its author ([own]) reads it at once. Its button is
/// `<idPrefix>.show-spoiler`.
class ReviewText extends StatefulWidget {
  const ReviewText({
    super.key,
    required this.text,
    required this.spoiler,
    required this.idPrefix,
    this.own = false,
  });

  final String text;
  final bool spoiler;
  final String idPrefix;

  /// The reader wrote it: no veil.
  final bool own;

  @override
  State<ReviewText> createState() => _ReviewTextState();
}

class _ReviewTextState extends State<ReviewText> {
  late bool _revealed = false;

  @override
  void didUpdateWidget(ReviewText old) {
    super.didUpdateWidget(old);
    if (old.text != widget.text || old.spoiler != widget.spoiler) {
      _revealed = false;
    }
  }

  bool get _shown => widget.own || !widget.spoiler || _revealed;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final palette = context.palette;
    if (_shown) {
      return TestId(
        '${widget.idPrefix}.text',
        child: Text(widget.text, style: theme.textTheme.bodyMedium),
      );
    }
    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s3,
        vertical: SolarisSpacing.s1,
      ),
      decoration: BoxDecoration(
        color: palette.spoilerVeil,
        borderRadius: BorderRadius.circular(SolarisRadius.s),
      ),
      child: Wrap(
        spacing: SolarisSpacing.s3,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          Text(
            'Contains spoilers',
            style: theme.textTheme.bodyMedium?.copyWith(
              color: palette.spoilerText,
            ),
          ),
          TestId(
            '${widget.idPrefix}.show-spoiler',
            child: TextButton(
              onPressed: () => setState(() => _revealed = true),
              child: const Text('Show spoiler'),
            ),
          ),
        ],
      ),
    );
  }
}
