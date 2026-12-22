import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:url_launcher/url_launcher.dart';

import '../theme/solaris_theme.dart';
import 'blue_tick.dart';
import 'ids.dart';
import 'spoiler_veil.dart';
import 'user_chip.dart';

/// Who a C-CHAT-BUBBLE belongs to.
enum BubbleKind {
  /// My own message, on the right in `accent.container`.
  mine,

  /// Someone else's, on the left in `surface.2`, with their name.
  theirs,

  /// A line in the timeline ("DENIZ STARTED A MOVIE NIGHT VOTE").
  system,

  /// "Message deleted" (someone else's; for mine use [ChatBubble.deleted]).
  deleted,
}

/// The delivery state of one of my messages.
enum BubbleState { sent, sending, failed, refused }

/// One https link in a message, with the text around it.
typedef TextPart = ({String text, bool link});

final _link = RegExp(r'https://[^\s<>"]+', caseSensitive: false);

/// A message split into plain text and https links (http is refused by the server).
List<TextPart> linkParts(String text) {
  final parts = <TextPart>[];
  var at = 0;
  for (final match in _link.allMatches(text)) {
    var end = match.end;
    // A sentence's full stop or comma after a link is not part of it.
    while (end > match.start && '.,;:!?)'.contains(text[end - 1])) {
      end--;
    }
    if (match.start > at) {
      parts.add((text: text.substring(at, match.start), link: false));
    }
    parts.add((text: text.substring(match.start, end), link: true));
    at = end;
  }
  if (at < text.length) parts.add((text: text.substring(at), link: false));
  return parts;
}

/// C-CHAT-BUBBLE: a message in a room or conversation (M-CHAT-10, M-CHAT-09).
///
/// Theirs on the left with the avatar (the last of a run, [showAvatar]) and the name, blue
/// tick, [role] and [time] (the first of a run, [showAuthor]); the name and avatar open the
/// author's cinema ([onAuthorTap]). Mine on the right. The text's https links open in the
/// browser. A [spoiler] (tagged, with [spoilerFilm], or marked by a moderator) is veiled until
/// the reader reveals it ([revealed] and [onReveal] when the screen remembers it); the hidden
/// text is not in the widget tree before that. A [deleted] message says [deletedText]. A Movie
/// Night or Film Event card goes into [card]. States for my messages: sending ("Sending…"),
/// failed (Not sent · [onRetry]), refused ([refusedReason]; the screen puts the text back in
/// the composer). [onLongPress] opens the message menu (Report, Block, Delete).
///
/// Test ids: [id] on the message, `<id>.text` on its text, `<id>.show-spoiler` on the veil,
/// `<id>.retry` on Retry.
class ChatBubble extends StatefulWidget {
  const ChatBubble({
    super.key,
    this.id,
    required this.kind,
    this.text = '',
    this.authorName,
    this.authorUsername,
    this.authorVerified = false,
    this.role,
    this.time,
    this.spoiler = false,
    this.spoilerFilm,
    this.revealed,
    this.onReveal,
    this.deleted = false,
    this.deletedText = 'Message deleted',
    this.state = BubbleState.sent,
    this.refusedReason,
    this.onRetry,
    this.onLongPress,
    this.onAuthorTap,
    this.showAuthor = true,
    this.showAvatar = true,
    this.card,
    this.cardLine,
    this.avatar,
    this.quote,
  });

  final String? id;
  final BubbleKind kind;
  final String text;

  /// The author's display name (theirs).
  final String? authorName;
  final String? authorUsername;
  final bool authorVerified;

  /// "OWNER", "ROOM MOD".
  final String? role;

  /// "20:12".
  final String? time;

  /// Veiled until the reader reveals it (also when only [spoilerFilm] is given).
  final bool spoiler;
  final String? spoilerFilm;

  /// Controlled from outside when given (the timeline remembers what was revealed).
  final bool? revealed;
  final VoidCallback? onReveal;
  final bool deleted;

  /// "Message deleted", or "You deleted this message" for mine.
  final String deletedText;
  final BubbleState state;
  final String? refusedReason;
  final VoidCallback? onRetry;
  final VoidCallback? onLongPress;

  /// Opens the author's cinema (their name and avatar are links).
  final VoidCallback? onAuthorTap;

  /// The first of a run of messages shows the name; the last one the avatar.
  final bool showAuthor;
  final bool showAvatar;

  /// A Movie Night or Film Event card instead of text. It takes the full width under the
  /// system line [cardLine] ("Ece created a Film Event"), with no avatar or bubble (M-EVENT-03,
  /// RR-025).
  final Widget? card;
  final String? cardLine;

  /// The author's avatar in place of the initials (their profile photo, BG-CHAT-01).
  final Widget? avatar;

  /// The message this one answers, drawn above its text (a reply, BG-CHAT-11).
  final Widget? quote;

  @override
  State<ChatBubble> createState() => _ChatBubbleState();
}

class _ChatBubbleState extends State<ChatBubble> {
  bool _revealed = false;

  bool get _shown => widget.revealed ?? _revealed;

  void _reveal() {
    setState(() => _revealed = true);
    widget.onReveal?.call();
  }

  /// A plan card: the system line, then the card across the timeline.
  Widget _cardItem(BuildContext context, Widget card) {
    final colors = context.colors;
    final line = widget.cardLine;
    final onLongPress = widget.onLongPress;
    return withTestId(
      widget.id,
      Semantics(
        container: true,
        onLongPress: onLongPress,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onLongPress: onLongPress,
          child: Padding(
            padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                if (line != null) ...[
                  Row(
                    children: [
                      Expanded(child: Divider(color: colors.outlineSubtle)),
                      Padding(
                        padding: const EdgeInsets.symmetric(
                          horizontal: SolarisSpacing.s3,
                        ),
                        child: Text(
                          line.toUpperCase(),
                          semanticsLabel: line,
                          style: context.type.monoS.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                      ),
                      Expanded(child: Divider(color: colors.outlineSubtle)),
                    ],
                  ),
                  const SizedBox(height: SolarisSpacing.s2),
                ],
                card,
              ],
            ),
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final id = widget.id;

    if (widget.kind == BubbleKind.system) {
      return withTestId(
        id,
        Padding(
          padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
          child: Row(
            children: [
              Expanded(child: Divider(color: colors.outlineSubtle)),
              Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s3 - 2,
                ),
                child: Text(
                  widget.text.toUpperCase(),
                  textAlign: TextAlign.center,
                  style: type.monoS.copyWith(color: colors.textSecondary),
                ),
              ),
              Expanded(child: Divider(color: colors.outlineSubtle)),
            ],
          ),
        ),
      );
    }

    final card = widget.card;
    if (card != null && !widget.deleted) return _cardItem(context, card);

    final mine = widget.kind == BubbleKind.mine;
    final deleted = widget.deleted || widget.kind == BubbleKind.deleted;
    final state = widget.state;
    final veiled =
        (widget.spoiler || widget.spoilerFilm != null) && !deleted && !_shown;
    const r = Radius.circular(SolarisRadius.l);
    const tail = Radius.circular(SolarisRadius.xs);
    final shape = BorderRadius.only(
      topLeft: r,
      topRight: r,
      bottomLeft: mine ? r : tail,
      bottomRight: mine ? tail : r,
    );
    final failed = state == BubbleState.failed || state == BubbleState.refused;

    Widget shell(Widget child, {Color? color, Border? border}) => Container(
      padding: const EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s4 - 2,
        vertical: SolarisSpacing.s3 - 2,
      ),
      decoration: BoxDecoration(
        color: color ?? (mine ? colors.accentContainer : colors.surface2),
        borderRadius: shape,
        border: border,
      ),
      child: child,
    );

    Widget content;
    if (deleted) {
      content = shell(
        Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Symbols.block_rounded, size: 16, color: colors.textTertiary),
            const SizedBox(width: SolarisSpacing.s2),
            Flexible(
              child: Text(
                widget.deletedText,
                style: type.bodyM.copyWith(
                  color: colors.textTertiary,
                  fontStyle: FontStyle.italic,
                ),
              ),
            ),
          ],
        ),
        color: Colors.transparent,
        border: Border.all(color: colors.outlineStrong),
      );
    } else if (widget.card != null) {
      content = widget.card!;
    } else if (veiled) {
      final film = widget.spoilerFilm;
      final label = film == null ? 'Spoiler · tap to reveal' : 'Spoiler: $film';
      content = SpoilerVeil(
        id: id == null ? null : '$id.show-spoiler',
        filmTitle: film,
        revealed: false,
        onReveal: _reveal,
        alignStart: true,
        borderRadius: SolarisRadius.l,
        // Only the size of the label goes under the veil: the hidden text stays out of the tree.
        child: shell(
          Opacity(
            opacity: 0,
            child: Padding(
              padding: const EdgeInsets.only(left: 28),
              child: Text(label, maxLines: 1, style: type.labelL),
            ),
          ),
        ),
      );
    } else {
      final text = withTestId(
        id == null ? null : '$id.text',
        LinkText(text: widget.text),
      );
      final quote = widget.quote;
      content = shell(
        quote == null
            ? text
            : Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  quote,
                  const SizedBox(height: SolarisSpacing.s2),
                  text,
                ],
              ),
        color: failed ? colors.dangerContainer : null,
        border: failed ? Border.all(color: colors.dangerText) : null,
      );
    }
    if (state == BubbleState.sending) {
      content = Opacity(opacity: 0.7, child: content);
    }

    final time = widget.time;
    final status = switch (state) {
      BubbleState.sending => Text(
        'Sending…',
        style: type.labelM.copyWith(color: colors.textTertiary),
      ),
      BubbleState.failed => Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(Symbols.error_rounded, size: 16, color: colors.dangerText),
          const SizedBox(width: SolarisSpacing.s1),
          Text(
            'Not sent',
            style: type.labelM.copyWith(color: colors.dangerText),
          ),
          if (widget.onRetry != null)
            withTestId(
              id == null ? null : '$id.retry',
              TextButton(
                onPressed: widget.onRetry,
                style: TextButton.styleFrom(minimumSize: const Size(48, 48)),
                child: const Text('Retry'),
              ),
            ),
        ],
      ),
      BubbleState.refused => Text(
        widget.refusedReason ?? "Couldn't send this message.",
        style: type.labelM.copyWith(color: colors.dangerText),
      ),
      BubbleState.sent when mine && time != null => Text(
        time,
        style: type.labelM.copyWith(color: colors.textTertiary),
      ),
      BubbleState.sent => null,
    };

    final name = widget.authorName ?? widget.authorUsername;
    final column = Column(
      crossAxisAlignment: mine
          ? CrossAxisAlignment.end
          : CrossAxisAlignment.start,
      mainAxisSize: MainAxisSize.min,
      children: [
        if (!mine && widget.showAuthor && name != null)
          // The sender line answers across the bubble's width, its spacing included, not only
          // on the name's letters (RR-086).
          GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: widget.onAuthorTap,
            child: Padding(
              padding: const EdgeInsets.only(bottom: SolarisSpacing.s1),
              child: Row(
                children: [
                  Flexible(
                    child: Text(
                      name,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: type.labelM.copyWith(color: colors.textSecondary),
                    ),
                  ),
                  if (widget.authorVerified) ...[
                    const SizedBox(width: SolarisSpacing.s1),
                    BlueTick(
                      size: 14,
                      explainFor: widget.authorUsername ?? name,
                    ),
                  ],
                  if (widget.role != null) ...[
                    const SizedBox(width: SolarisSpacing.s1 + 2),
                    RoleBadge(text: widget.role!),
                  ],
                  if (time != null) ...[
                    const SizedBox(width: SolarisSpacing.s1 + 2),
                    Text(
                      time,
                      style: type.labelM.copyWith(color: colors.textTertiary),
                    ),
                  ],
                ],
              ),
            ),
          ),
        content,
        if (status != null)
          Padding(padding: const EdgeInsets.only(top: 2), child: status),
      ],
    );

    final onLongPress = widget.onLongPress;
    return withTestId(
      id,
      Semantics(
        container: true,
        label: [
          if (mine) 'You' else ?name,
          ?time,
          if (deleted) widget.deletedText,
          if (veiled)
            'spoiler${widget.spoilerFilm == null ? '' : ' about ${widget.spoilerFilm}'}',
        ].join(', '),
        onLongPress: onLongPress,
        child: GestureDetector(
          // The whole row answers a long press, not only the bubble.
          behavior: HitTestBehavior.opaque,
          onLongPress: onLongPress,
          child: _withAvatarTarget(
            enabled:
                !mine &&
                widget.showAvatar &&
                name != null &&
                widget.onAuthorTap != null,
            child: Padding(
              padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s1),
              child: Row(
                mainAxisAlignment: mine
                    ? MainAxisAlignment.end
                    : MainAxisAlignment.start,
                crossAxisAlignment: CrossAxisAlignment.end,
                children: [
                  if (!mine) ...[
                    SizedBox(
                      width: SolarisSize.avatarS,
                      child: widget.showAvatar && name != null
                          ? widget.avatar ??
                                Avatar(name: name, size: SolarisSize.avatarS)
                          : null,
                    ),
                    const SizedBox(width: SolarisSpacing.s2),
                  ],
                  Flexible(
                    child: FractionallySizedBox(
                      alignment: mine
                          ? Alignment.centerRight
                          : Alignment.centerLeft,
                      widthFactor: widget.card == null ? 0.82 : 1,
                      child: Align(
                        alignment: mine
                            ? Alignment.centerRight
                            : Alignment.centerLeft,
                        child: column,
                      ),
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

  /// The avatar's column answers taps over the whole row's height (at least 48 dp: a one-line
  /// bubble and the row's padding), not only on the 32 dp circle (RR-086).
  Widget _withAvatarTarget({required bool enabled, required Widget child}) {
    if (!enabled) return child;
    return Stack(
      children: [
        ConstrainedBox(
          constraints: const BoxConstraints(minHeight: SolarisSize.touchMin),
          child: child,
        ),
        Positioned(
          left: 0,
          top: 0,
          bottom: 0,
          width: SolarisSize.avatarS + SolarisSpacing.s2,
          child: Semantics(
            button: true,
            label:
                'Open ${widget.authorUsername ?? widget.authorName}\'s cinema',
            child: GestureDetector(
              behavior: HitTestBehavior.opaque,
              onTap: widget.onAuthorTap,
            ),
          ),
        ),
      ],
    );
  }
}

/// Message text with its https links underlined; a link opens in the browser.
class LinkText extends StatefulWidget {
  const LinkText({super.key, required this.text});

  final String text;

  @override
  State<LinkText> createState() => _LinkTextState();
}

class _LinkTextState extends State<LinkText> {
  final _recognizers = <TapGestureRecognizer>[];

  @override
  void dispose() {
    for (final recognizer in _recognizers) {
      recognizer.dispose();
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    for (final recognizer in _recognizers) {
      recognizer.dispose();
    }
    _recognizers.clear();
    final colors = context.colors;
    final style = context.type.bodyL.copyWith(color: colors.textPrimary);
    final parts = linkParts(widget.text);
    if (parts.every((part) => !part.link)) {
      return Text(widget.text, style: style);
    }
    final spans = <InlineSpan>[];
    for (final part in parts) {
      if (!part.link) {
        spans.add(TextSpan(text: part.text));
        continue;
      }
      final recognizer = TapGestureRecognizer()
        ..onTap = () => launchUrl(
          Uri.parse(part.text),
          mode: LaunchMode.externalApplication,
        );
      _recognizers.add(recognizer);
      spans.add(
        TextSpan(
          text: part.text,
          recognizer: recognizer,
          style: style.copyWith(
            color: colors.accentText,
            decoration: TextDecoration.underline,
            decorationColor: colors.accentText,
          ),
        ),
      );
    }
    return Text.rich(TextSpan(style: style, children: spans));
  }
}
