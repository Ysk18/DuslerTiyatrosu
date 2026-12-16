import 'package:flutter/material.dart';

import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// The words of the question a diary form asks before it throws away what the user typed
/// (copy.md): title, consequence, the button that leaves and the one that stays.
typedef DiscardWords = ({String title, String text, String leave, String keep});

/// M-DIARY-02.discard (copy.md): leaving a review with unsaved text.
const DiscardWords discardReview = (
  title: 'Discard this review?',
  text: "You'll lose what you wrote.",
  leave: 'Discard',
  keep: 'Keep writing',
);

/// M-DIARY-01, M-DIARY-03 `.edit-entry` (copy.md): leaving Log a film or Edit entry with changes.
const DiscardWords discardChanges = (
  title: 'Leave without saving?',
  text: 'Your changes will be lost.',
  leave: 'Leave',
  keep: 'Keep editing',
);

/// Asks [words] in a sheet drawn like M-DIARY-02.discard: `true` when the user chose to leave.
/// Ids: `<id>.discard-dialog`, `.discard-dialog.discard`, `.discard-dialog.keep`.
Future<bool> confirmDiscard(
  BuildContext context, {
  required String id,
  required DiscardWords words,
}) => confirmSheet(
  context,
  id: '$id.discard-dialog',
  words: words,
  leaveId: 'discard',
  keepId: 'keep',
);

/// A diary confirmation (C-CONFIRMATION) as the app's frames draw it (M-DIARY-02.discard,
/// M-DIARY-04.delete-confirmation): a sheet with the title in capitals, the consequence, then the
/// destructive button above the one that stays. `true` when the user chose [DiscardWords.leave].
/// Ids: `<id>`, `<id>.<leaveId>`, `<id>.<keepId>`.
Future<bool> confirmSheet(
  BuildContext context, {
  required String id,
  required DiscardWords words,
  String leaveId = 'confirm',
  String keepId = 'cancel',
}) async {
  final leave = await showModalBottomSheet<bool>(
    context: context,
    useRootNavigator: true,
    showDragHandle: true,
    builder: (context) {
      final theme = Theme.of(context);
      final palette = context.palette;
      return TestId(
        id,
        child: SafeArea(
          child: Padding(
            // The frame's sheet: 20 px sides and bottom, 12 px between every line.
            padding: const EdgeInsets.fromLTRB(
              SolarisSpacing.s5,
              0,
              SolarisSpacing.s5,
              SolarisSpacing.s5,
            ),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                // Sheet titles are set in the display face in capitals, as the frames
                // draw them and the app's other sheets (Add to list, Filters) do.
                Semantics(
                  header: true,
                  child: Text(
                    words.title.toUpperCase(),
                    style: theme.textTheme.headlineSmall,
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s3),
                Text(
                  words.text,
                  style: theme.textTheme.bodyMedium?.copyWith(
                    color: palette.textSecondary,
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s3),
                TestId(
                  '$id.$leaveId',
                  child: OutlinedButton(
                    style: OutlinedButton.styleFrom(
                      foregroundColor: palette.dangerText,
                      backgroundColor: Colors.transparent,
                      side: BorderSide(color: palette.dangerText, width: 1.5),
                    ),
                    onPressed: () => Navigator.of(context).pop(true),
                    child: Text(words.leave),
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s3),
                TestId(
                  '$id.$keepId',
                  child: OutlinedButton(
                    style: OutlinedButton.styleFrom(
                      side: BorderSide(color: palette.outlineSubtle),
                    ),
                    onPressed: () => Navigator.of(context).pop(false),
                    child: Text(words.keep),
                  ),
                ),
              ],
            ),
          ),
        ),
      );
    },
  );
  return leave ?? false;
}

/// Guards a diary form against system Back (UI-184): while [dirty], Back runs [onBack] (which
/// asks [confirmDiscard] and leaves itself) instead of closing the screen.
class DiscardGuard extends StatelessWidget {
  const DiscardGuard({
    super.key,
    required this.dirty,
    required this.onBack,
    required this.child,
  });

  final bool dirty;
  final VoidCallback onBack;
  final Widget child;

  @override
  Widget build(BuildContext context) => PopScope<Object?>(
    canPop: !dirty,
    onPopInvokedWithResult: (didPop, _) {
      if (!didPop) onBack();
    },
    child: child,
  );
}
