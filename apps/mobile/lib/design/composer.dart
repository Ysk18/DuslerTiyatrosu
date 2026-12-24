import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';
import 'toast.dart';

/// C-COMPOSER: the message input of a room or conversation, with the New… button ([onAdd]),
/// the spoiler toggle and Send. States: empty, typing, near the limit (the counter shows from
/// 90 % of [maxLength], 2,000), spoiler on ([spoilerFilm], with [onClearSpoiler]), disabled
/// with [disabledReason] (removed from the room, blocked).
class Composer extends StatefulWidget {
  const Composer({
    super.key,
    this.id,
    this.controller,
    required this.onSend,
    this.onAdd,
    this.onSpoiler,
    this.spoilerFilm,
    this.onClearSpoiler,
    this.hint = 'Message',
    this.maxLength = 2000,
    this.disabledReason,
    this.sending = false,
    this.focusNode,
  });

  /// The test id; the parts are `<id>.field`, `<id>.send`, `<id>.add`, `<id>.spoiler`.
  final String? id;
  final TextEditingController? controller;

  /// Gets the trimmed text; the screen clears the field once the message is stored.
  final ValueChanged<String> onSend;
  final VoidCallback? onAdd;

  /// Turns the spoiler mark on (pick the film).
  final VoidCallback? onSpoiler;
  final String? spoilerFilm;
  final VoidCallback? onClearSpoiler;
  final String hint;
  final int maxLength;

  /// Replaces the composer with this line when sending is not possible.
  final String? disabledReason;
  final bool sending;
  final FocusNode? focusNode;

  @override
  State<Composer> createState() => _ComposerState();
}

class _ComposerState extends State<Composer> {
  TextEditingController? _own;

  TextEditingController get _controller =>
      widget.controller ?? (_own ??= TextEditingController());

  @override
  void initState() {
    super.initState();
    _controller.addListener(_changed);
  }

  void _changed() => setState(() {});

  @override
  void dispose() {
    _controller.removeListener(_changed);
    _own?.dispose();
    // After this frame: a toast cannot move while the page is taken down.
    WidgetsBinding.instance.addPostFrameCallback(
      (_) => keepToastsAbove(this, 0),
    );
    super.dispose();
  }

  String? _sub(String part) => widget.id == null ? null : '${widget.id}.$part';

  @override
  Widget build(BuildContext context) {
    final onScreen =
        (ModalRoute.isCurrentOf(context) ?? true) &&
        TickerMode.valuesOf(context).enabled;
    final inset = MediaQuery.paddingOf(context).bottom;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      final height = this.context.size?.height ?? 0;
      keepToastsAbove(this, onScreen ? height - inset : 0);
    });
    final colors = context.colors;
    final type = context.type;
    final reason = widget.disabledReason;
    if (reason != null) {
      return withTestId(
        widget.id,
        Container(
          color: colors.surface1,
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          child: SafeArea(
            top: false,
            child: Row(
              children: [
                Icon(
                  Symbols.lock_rounded,
                  size: 18,
                  color: colors.textTertiary,
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  child: Text(
                    reason,
                    style: type.bodyM.copyWith(color: colors.textSecondary),
                  ),
                ),
              ],
            ),
          ),
        ),
      );
    }
    final text = _controller.text.trim();
    final length = _controller.text.characters.length;
    final canSend =
        text.isNotEmpty && length <= widget.maxLength && !widget.sending;
    final spoiler = widget.spoilerFilm;
    final spoilerOn = spoiler != null;
    return withTestId(
      widget.id,
      Container(
        decoration: BoxDecoration(
          color: colors.surface0,
          border: Border(top: BorderSide(color: colors.outlineSubtle)),
        ),
        padding: const EdgeInsets.fromLTRB(
          SolarisSpacing.s1,
          SolarisSpacing.s2,
          SolarisSpacing.s1,
          SolarisSpacing.s2,
        ),
        child: SafeArea(
          top: false,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              if (spoilerOn)
                Padding(
                  padding: const EdgeInsets.fromLTRB(
                    SolarisSpacing.s3,
                    0,
                    SolarisSpacing.s3,
                    SolarisSpacing.s2,
                  ),
                  child: Row(
                    children: [
                      Icon(
                        Symbols.visibility_off_rounded,
                        size: 18,
                        color: colors.spoilerText,
                      ),
                      const SizedBox(width: SolarisSpacing.s2),
                      Expanded(
                        child: Text(
                          'Spoiler: $spoiler',
                          style: type.labelL.copyWith(
                            color: colors.spoilerText,
                          ),
                        ),
                      ),
                      if (widget.onClearSpoiler != null)
                        withTestId(
                          _sub('clear-spoiler'),
                          IconButton(
                            tooltip: 'Remove spoiler mark',
                            onPressed: widget.onClearSpoiler,
                            icon: Icon(
                              Symbols.close_rounded,
                              size: 18,
                              color: colors.spoilerText,
                            ),
                          ),
                        ),
                    ],
                  ),
                ),
              Row(
                crossAxisAlignment: CrossAxisAlignment.end,
                children: [
                  if (widget.onAdd != null)
                    withTestId(
                      _sub('add'),
                      IconButton(
                        tooltip: 'New Movie Night or Film Event',
                        onPressed: widget.onAdd,
                        icon: Icon(
                          Symbols.add_circle_rounded,
                          color: colors.accentText,
                        ),
                      ),
                    )
                  else
                    const SizedBox(width: SolarisSpacing.s2),
                  Expanded(
                    child: withTestId(
                      _sub('field'),
                      TextField(
                        controller: _controller,
                        focusNode: widget.focusNode,
                        minLines: 1,
                        maxLines: 5,
                        keyboardType: TextInputType.multiline,
                        textCapitalization: TextCapitalization.sentences,
                        style: type.bodyL,
                        decoration: InputDecoration(
                          hintText: widget.hint,
                          isDense: true,
                          filled: true,
                          fillColor: spoilerOn
                              ? colors.spoilerVeil
                              : colors.surface1,
                          contentPadding: const EdgeInsets.symmetric(
                            horizontal: SolarisSpacing.s4,
                            vertical: SolarisSpacing.s3,
                          ),
                          border: OutlineInputBorder(
                            borderRadius: BorderRadius.circular(
                              SolarisRadius.sheet + 4,
                            ),
                            borderSide: BorderSide(color: colors.outlineStrong),
                          ),
                          enabledBorder: OutlineInputBorder(
                            borderRadius: BorderRadius.circular(
                              SolarisRadius.sheet + 4,
                            ),
                            borderSide: BorderSide(color: colors.outlineStrong),
                          ),
                          focusedBorder: OutlineInputBorder(
                            borderRadius: BorderRadius.circular(
                              SolarisRadius.sheet + 4,
                            ),
                            borderSide: BorderSide(
                              color: colors.accentText,
                              width: 2,
                            ),
                          ),
                          suffixIcon: widget.onSpoiler == null
                              ? null
                              : withTestId(
                                  _sub('spoiler'),
                                  IconButton(
                                    tooltip: spoilerOn
                                        ? 'Spoiler on: $spoiler'
                                        : 'Mark as spoiler',
                                    onPressed: widget.onSpoiler,
                                    icon: Icon(
                                      Symbols.visibility_off_rounded,
                                      fill: spoilerOn ? 1 : 0,
                                      color: spoilerOn
                                          ? colors.spoilerText
                                          : colors.textSecondary,
                                    ),
                                  ),
                                ),
                        ),
                      ),
                    ),
                  ),
                  withTestId(
                    _sub('send'),
                    IconButton(
                      tooltip: 'Send',
                      onPressed: canSend ? () => widget.onSend(text) : null,
                      icon: widget.sending
                          ? SizedBox.square(
                              dimension: 20,
                              child: CircularProgressIndicator(
                                strokeWidth: 2,
                                color: colors.textSecondary,
                              ),
                            )
                          : Icon(
                              Symbols.send_rounded,
                              fill: canSend ? 1 : 0,
                              color: canSend
                                  ? colors.accentText
                                  : colors.textTertiary,
                            ),
                    ),
                  ),
                ],
              ),
              if (length >= widget.maxLength * 0.9)
                Padding(
                  padding: const EdgeInsets.only(
                    right: SolarisSpacing.s4,
                    top: 2,
                  ),
                  child: Text(
                    '$length / ${widget.maxLength}',
                    textAlign: TextAlign.end,
                    semanticsLabel:
                        '${widget.maxLength - length} characters left',
                    style: type.monoS.copyWith(
                      color: length > widget.maxLength
                          ? colors.dangerText
                          : colors.textTertiary,
                    ),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}
