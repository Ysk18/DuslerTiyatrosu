import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../api/generated/matches/models/relation.dart';
import '../theme/solaris_theme.dart';
import 'button.dart';
import 'dashed_border.dart';
import 'ids.dart';

/// The sizes of C-RELATION-BUTTON.
enum RelationButtonSize {
  /// The profile header: full-width buttons.
  l,

  /// Rows and cards.
  m,

  /// Member lists: icon buttons with a label for screen readers.
  s,
}

/// C-RELATION-BUTTON: where the viewer stands with a user, with the action for it: Send request,
/// Request sent (dashed; tap to Withdraw), Accept / Decline, Message. Labels include the name
/// ("Accept match request from deniz").
///
/// This is the look only: the social area wires the calls, the confirmations and the matched
/// moment. Test ids are fixed (the acceptance tests use them on web and app):
/// `C-RELATION-BUTTON.send|withdraw|accept|decline|message` and `.error` for [error].
class RelationButton extends StatelessWidget {
  const RelationButton({
    super.key,
    required this.relation,
    required this.name,
    this.onSend,
    this.onWithdraw,
    this.onAccept,
    this.onDecline,
    this.onMessage,
    this.busy = false,
    this.error,
    this.size = RelationButtonSize.m,
    this.quiet = false,
  });

  static const id = 'C-RELATION-BUTTON';

  /// Send request as a secondary button: for a weak match (a film twin under 10%, UI-168), so
  /// it is not offered as strongly as a close twin.
  final bool quiet;

  final Relation relation;

  /// The other user's username, for the labels.
  final String name;
  final VoidCallback? onSend;
  final VoidCallback? onWithdraw;
  final VoidCallback? onAccept;
  final VoidCallback? onDecline;
  final VoidCallback? onMessage;

  /// A call is running: every button is disabled.
  final bool busy;

  /// The last failure, shown under the buttons.
  final String? error;
  final RelationButtonSize size;

  VoidCallback? _act(VoidCallback? action) => busy ? null : action;

  Widget _button({
    required String element,
    required String label,
    required String semantics,
    required IconData icon,
    required VoidCallback? onPressed,
    ButtonVariant variant = ButtonVariant.secondary,
    bool dashed = false,
  }) {
    if (size == RelationButtonSize.s) {
      return withTestId(
        '$id.$element',
        _IconAction(
          label: semantics,
          icon: icon,
          primary: variant == ButtonVariant.primary,
          onPressed: _act(onPressed),
        ),
      );
    }
    final button = Button(
      id: '$id.$element',
      label: label,
      icon: icon,
      variant: variant,
      semanticLabel: semantics,
      expand: size == RelationButtonSize.l,
      loading: busy && variant == ButtonVariant.primary,
      onPressed: _act(onPressed),
    );
    return dashed ? DashedBorder(child: button) : button;
  }

  @override
  Widget build(BuildContext context) {
    final buttons = switch (relation) {
      Relation.none => [
        _button(
          element: 'send',
          label: 'Send request',
          semantics: 'Send match request to $name',
          icon: Symbols.person_add_rounded,
          onPressed: onSend,
          variant: quiet ? ButtonVariant.secondary : ButtonVariant.primary,
        ),
      ],
      Relation.requestSent => [
        _button(
          element: 'withdraw',
          label: 'Request sent',
          semantics: 'Request sent to $name. Withdraw',
          icon: Symbols.schedule_rounded,
          onPressed: onWithdraw,
          dashed: true,
        ),
      ],
      Relation.requestReceived => [
        _button(
          element: 'accept',
          label: 'Accept',
          semantics: 'Accept match request from $name',
          icon: Symbols.check_rounded,
          onPressed: onAccept,
          variant: ButtonVariant.primary,
        ),
        _button(
          element: 'decline',
          label: 'Decline',
          semantics: 'Decline match request from $name',
          icon: Symbols.close_rounded,
          onPressed: onDecline,
        ),
      ],
      Relation.matched => [
        _button(
          element: 'message',
          label: 'Message',
          semantics: 'Message $name',
          icon: Symbols.chat_rounded,
          onPressed: onMessage,
        ),
      ],
    };
    final colors = context.colors;
    final failure = error;
    final full = size == RelationButtonSize.l;
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: full
          ? CrossAxisAlignment.stretch
          : CrossAxisAlignment.end,
      children: [
        if (full)
          Row(
            children: [
              for (var i = 0; i < buttons.length; i++) ...[
                if (i > 0) const SizedBox(width: SolarisSpacing.s2),
                Expanded(child: buttons[i]),
              ],
            ],
          )
        else
          Wrap(spacing: SolarisSpacing.s2, children: buttons),
        if (failure != null)
          withTestId(
            '$id.error',
            Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s1),
              child: Semantics(
                liveRegion: true,
                child: Text(
                  failure,
                  textAlign: full ? TextAlign.start : TextAlign.end,
                  style: context.type.labelM.copyWith(
                    color: colors.dangerText,
                    fontWeight: FontWeight.w400,
                  ),
                ),
              ),
            ),
          ),
      ],
    );
  }
}

class _IconAction extends StatelessWidget {
  const _IconAction({
    required this.label,
    required this.icon,
    required this.primary,
    required this.onPressed,
  });

  final String label;
  final IconData icon;
  final bool primary;
  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return IconButton(
      tooltip: label,
      onPressed: onPressed,
      style: IconButton.styleFrom(
        backgroundColor: primary ? colors.accentFill : colors.surface2,
        foregroundColor: primary ? colors.accentOnFill : colors.textPrimary,
        side: primary ? null : BorderSide(color: colors.outlineSubtle),
      ),
      icon: Icon(icon, size: 20),
    );
  }
}
