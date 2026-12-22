import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// The tone of a [FieldNote]: its icon and colour.
enum FieldNoteTone {
  /// "Available", "Strong password": `success.text` with a filled tick.
  ok,

  /// "Checking availability…": quiet, with the info icon (the field shows the spinner).
  pending,

  /// The estimator's warning: `warning.text`.
  warn,

  /// "Needs to be Good (3 of 4) or stronger": `danger.text`.
  error,
}

/// A status line under a field (C-TEXT-FIELD help lines), above the hint or the error.
@immutable
class FieldNote {
  const FieldNote(this.tone, this.text, {this.id});

  final FieldNoteTone tone;
  final String text;

  /// The line's test id (`M-AUTH-02.username-available`).
  final String? id;
}

/// The kinds of C-TEXT-FIELD.
enum TextFieldKind {
  /// One line.
  text,

  /// Several lines; give `maxLength` for the counter.
  multiline,

  /// Hidden text with a Show / Hide button and an optional strength meter.
  password,

  /// A search box with the search icon and a clear button.
  search,

  /// A code in IBM Plex Mono (invite codes).
  code,

  /// A code to type in large, spaced IBM Plex Mono, the field's only content (M-CHAT-06 Join
  /// with code: "XXXX-XXXX").
  codeLarge,
}

/// C-TEXT-FIELD: the label above a 52 dp field (`surface.1`, radius m, `outline.strong`), the
/// focus ring in `accent.text`, and the error or content-filter refusal under the field in
/// `danger.text` with its icon (the text the user typed stays). Screen readers hear the label
/// with the field and the error as its hint (components.md: error tied to the field).
/// [prefixText] sits inside the field before the value ("@"); [hideLabel] keeps the label only
/// for screen readers (a search field).
///
/// A field scrolls itself above the keyboard when it gets focus (UI-180): inside a scroll view
/// it asks for [scrollPadding] of room below it, so the label and the error stay visible too.
class SolarisTextField extends StatefulWidget {
  const SolarisTextField({
    super.key,
    this.id,
    required this.label,
    this.controller,
    this.focusNode,
    this.kind = TextFieldKind.text,
    this.hint,
    this.errorText,
    this.helperText,
    this.maxLength,
    this.alwaysShowCounter = false,
    this.keyboardType,
    this.textInputAction,
    this.autofillHints,
    this.textCapitalization = TextCapitalization.none,
    this.onChanged,
    this.onSubmitted,
    this.enabled = true,
    this.readOnly = false,
    this.autofocus = false,
    this.minLines,
    this.maxLines,
    this.trailing,
    this.strength,
    this.strengthLabel,
    this.notes = const [],
    this.inputFormatters,
    this.scrollPadding = const EdgeInsets.fromLTRB(20, 20, 20, 96),
    this.prefixText,
    this.hideLabel = false,
  });

  /// The test id of the field (`M-AUTH-04.email`); the error carries `<id>.error`.
  final String? id;

  /// The visible label above the field, also its name for screen readers.
  final String label;
  final TextEditingController? controller;
  final FocusNode? focusNode;
  final TextFieldKind kind;

  /// Placeholder text inside the empty field.
  final String? hint;

  /// An error or a content-filter refusal; the field turns `danger` and keeps the text.
  final String? errorText;

  /// A calm hint under the field when there is no error.
  final String? helperText;

  /// The most characters it takes. The counter shows from 80 % of it (or always, with
  /// [alwaysShowCounter]) and is announced when 50 or fewer are left.
  final int? maxLength;
  final bool alwaysShowCounter;
  final TextInputType? keyboardType;
  final TextInputAction? textInputAction;
  final Iterable<String>? autofillHints;
  final TextCapitalization textCapitalization;
  final ValueChanged<String>? onChanged;
  final ValueChanged<String>? onSubmitted;
  final bool enabled;
  final bool readOnly;
  final bool autofocus;
  final int? minLines;
  final int? maxLines;

  /// A widget at the end of the field (a "checking" spinner, a success tick).
  final Widget? trailing;

  /// Password strength 0–4 (the estimator's score) for the meter under a
  /// [TextFieldKind.password] field: that many of four bars filled. Its test id is
  /// `<id>.strength`.
  final int? strength;

  /// The meter's word ("Strong"); the meter writes it in capitals with the score, "STRONG · 4/4".
  final String? strengthLabel;

  /// Status lines under the field, each with its icon ("Available", "Checking availability…",
  /// "Strong password"), above the hint or the error.
  final List<FieldNote> notes;
  final List<TextInputFormatter>? inputFormatters;
  final EdgeInsets scrollPadding;

  /// Text inside the field before what is typed, not part of the value (the "@" of a
  /// username).
  final String? prefixText;

  /// Draws no label above the field (a search box with its placeholder); [label] still names
  /// the field for screen readers.
  final bool hideLabel;

  @override
  State<SolarisTextField> createState() => _SolarisTextFieldState();
}

class _SolarisTextFieldState extends State<SolarisTextField> {
  TextEditingController? _ownController;
  FocusNode? _ownFocus;
  bool _obscured = true;

  TextEditingController get _controller =>
      widget.controller ?? (_ownController ??= TextEditingController());
  FocusNode get _focus => widget.focusNode ?? (_ownFocus ??= FocusNode());

  @override
  void initState() {
    super.initState();
    _focus.addListener(_changed);
    _controller.addListener(_changed);
  }

  @override
  void didUpdateWidget(SolarisTextField old) {
    super.didUpdateWidget(old);
    if (old.focusNode != widget.focusNode) {
      (old.focusNode ?? _ownFocus)?.removeListener(_changed);
      _focus.addListener(_changed);
    }
    if (old.controller != widget.controller) {
      (old.controller ?? _ownController)?.removeListener(_changed);
      _controller.addListener(_changed);
    }
  }

  void _changed() {
    if (mounted) setState(() {});
  }

  @override
  void dispose() {
    _focus.removeListener(_changed);
    _controller.removeListener(_changed);
    _ownController?.dispose();
    _ownFocus?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final error = widget.errorText;
    final focused = _focus.hasFocus;
    final kind = widget.kind;
    final labelColor = error != null
        ? colors.dangerText
        : focused
        ? colors.accentText
        : colors.textSecondary;
    final borderColor = error != null
        ? colors.dangerText
        : focused
        ? colors.accentText
        : widget.readOnly || !widget.enabled
        ? colors.outlineSubtle
        : colors.outlineStrong;
    final borderWidth = error != null || focused ? 2.0 : 1.0;
    final border = OutlineInputBorder(
      borderRadius: BorderRadius.circular(SolarisRadius.m),
      borderSide: BorderSide(color: borderColor, width: borderWidth),
    );

    final textStyle = switch (kind) {
      TextFieldKind.code => type.monoS.copyWith(
        fontSize: type.bodyL.fontSize,
        height: type.bodyL.height,
      ),
      TextFieldKind.codeLarge => type.monoS.copyWith(
        fontSize: 24,
        height: 32 / 24,
        letterSpacing: 3,
        fontWeight: FontWeight.w600,
        fontVariations: const [FontVariation('wght', 600)],
      ),
      _ => type.bodyL,
    };
    final length = _controller.text.characters.length;
    final limit = widget.maxLength;
    final showCounter =
        limit != null && (widget.alwaysShowCounter || length >= limit * 0.8);
    final left = limit == null ? 0 : limit - length;

    Widget? suffix;
    if (kind == TextFieldKind.password) {
      suffix = IconButton(
        tooltip: _obscured ? 'Show password' : 'Hide password',
        onPressed: () => setState(() => _obscured = !_obscured),
        icon: Icon(
          _obscured
              ? Symbols.visibility_rounded
              : Symbols.visibility_off_rounded,
          size: 20,
          color: colors.textSecondary,
        ),
      );
    } else if (kind == TextFieldKind.search && _controller.text.isNotEmpty) {
      suffix = IconButton(
        tooltip: 'Clear',
        onPressed: () {
          _controller.clear();
          widget.onChanged?.call('');
        },
        icon: Icon(
          Symbols.close_rounded,
          size: 20,
          color: colors.textSecondary,
        ),
      );
    }
    if (widget.trailing != null) {
      suffix = Padding(
        padding: const EdgeInsets.only(right: SolarisSpacing.s3),
        child: widget.trailing,
      );
    }

    final multiline = kind == TextFieldKind.multiline;
    final prefix = widget.prefixText;
    final field = TextField(
      controller: _controller,
      focusNode: _focus,
      enabled: widget.enabled,
      readOnly: widget.readOnly,
      autofocus: widget.autofocus,
      obscureText: kind == TextFieldKind.password && _obscured,
      enableSuggestions: kind != TextFieldKind.password,
      autocorrect: kind == TextFieldKind.text || multiline,
      keyboardType:
          widget.keyboardType ??
          (multiline
              ? TextInputType.multiline
              : kind == TextFieldKind.password
              ? TextInputType.visiblePassword
              : TextInputType.text),
      textInputAction:
          widget.textInputAction ??
          (multiline
              ? TextInputAction.newline
              : kind == TextFieldKind.search
              ? TextInputAction.search
              : null),
      autofillHints: widget.autofillHints,
      textCapitalization:
          kind == TextFieldKind.code || kind == TextFieldKind.codeLarge
          ? TextCapitalization.characters
          : widget.textCapitalization,
      inputFormatters: widget.inputFormatters,
      maxLength: limit,
      maxLengthEnforcement: MaxLengthEnforcement.enforced,
      minLines: multiline ? (widget.minLines ?? 3) : 1,
      maxLines: multiline ? (widget.maxLines ?? 6) : 1,
      onChanged: widget.onChanged,
      onSubmitted: widget.onSubmitted,
      scrollPadding: widget.scrollPadding,
      style: textStyle,
      cursorColor: colors.accentText,
      decoration: InputDecoration(
        isDense: true,
        filled: true,
        fillColor: colors.surface1,
        hintText: widget.hint,
        hintStyle: textStyle.copyWith(color: colors.textTertiary),
        // The counter is drawn below, in the design's place and words.
        counterText: '',
        contentPadding: EdgeInsetsDirectional.fromSTEB(
          // Right after a prefix ("@ada"), else the 14 dp inset.
          prefix != null && kind != TextFieldKind.search
              ? 1
              : SolarisSpacing.s4 - 2,
          SolarisSpacing.s3 + 2,
          SolarisSpacing.s4 - 2,
          SolarisSpacing.s3 + 2,
        ),
        // The prefix is always shown (InputDecoration.prefixText hides while empty).
        prefixIcon: kind == TextFieldKind.search
            ? Icon(
                Symbols.search_rounded,
                size: 20,
                color: colors.textSecondary,
              )
            : prefix == null
            ? null
            : Padding(
                padding: const EdgeInsets.only(left: SolarisSpacing.s4 - 2),
                child: ExcludeSemantics(
                  child: Text(
                    prefix,
                    style: textStyle.copyWith(color: colors.textSecondary),
                  ),
                ),
              ),
        prefixIconConstraints: prefix == null || kind == TextFieldKind.search
            ? null
            : const BoxConstraints(minWidth: 0, minHeight: 0),
        suffixIcon: suffix,
        border: border,
        enabledBorder: border,
        focusedBorder: border,
        disabledBorder: border,
      ),
    );

    final below = <Widget>[
      if (error != null)
        Expanded(
          child: withTestId(
            widget.id == null ? null : '${widget.id}.error',
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Padding(
                  padding: const EdgeInsets.only(top: 1),
                  child: Icon(
                    Symbols.error_rounded,
                    size: 16,
                    color: colors.dangerText,
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s1),
                Expanded(
                  child: Text(
                    error,
                    style: type.labelM.copyWith(color: colors.dangerText),
                  ),
                ),
              ],
            ),
          ),
        )
      else if (widget.helperText != null)
        Expanded(
          child: Text(
            widget.helperText!,
            style: type.labelM.copyWith(color: colors.textTertiary),
          ),
        )
      else
        const Spacer(),
      if (showCounter)
        Padding(
          padding: const EdgeInsets.only(left: SolarisSpacing.s2),
          child: Text(
            '$length / $limit',
            semanticsLabel: left <= 50 ? '$left characters left' : '',
            style: type.monoS.copyWith(
              color: left <= 0 ? colors.dangerText : colors.textTertiary,
            ),
          ),
        ),
    ];
    final strength = widget.strength;

    return withTestId(
      widget.id,
      Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (!widget.hideLabel) ...[
            ExcludeSemantics(
              child: Text(
                widget.label,
                style: type.labelM.copyWith(color: labelColor),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s1 + 2),
          ],
          Semantics(label: widget.label, hint: error, child: field),
          if (kind == TextFieldKind.password && strength != null) ...[
            const SizedBox(height: SolarisSpacing.s2),
            withTestId(
              widget.id == null ? null : '${widget.id}.strength',
              _StrengthMeter(strength: strength, label: widget.strengthLabel),
            ),
          ],
          for (final note in widget.notes) ...[
            const SizedBox(height: SolarisSpacing.s1 + 2),
            withTestId(note.id, _Note(note: note)),
          ],
          if (error != null || widget.helperText != null || showCounter) ...[
            const SizedBox(height: SolarisSpacing.s1 + 2),
            Row(crossAxisAlignment: CrossAxisAlignment.start, children: below),
          ],
        ],
      ),
    );
  }
}

/// Four bars and the estimator's word with the score under a new password ("STRONG · 4/4"):
/// 0–1 danger, 2 warning, 3–4 success.
class _StrengthMeter extends StatelessWidget {
  const _StrengthMeter({required this.strength, this.label});

  final int strength;
  final String? label;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final level = strength.clamp(0, 4);
    final color = switch (level) {
      0 || 1 => colors.dangerText,
      2 => colors.warningText,
      _ => colors.successText,
    };
    final words = label == null ? null : '$label · $level/4';
    return Semantics(
      label: 'Password strength $level of 4${label == null ? '' : ', $label'}',
      excludeSemantics: true,
      child: Row(
        children: [
          for (var i = 0; i < 4; i++) ...[
            Expanded(
              child: Container(
                height: 4,
                decoration: BoxDecoration(
                  color: i < level ? color : colors.surface3,
                  borderRadius: BorderRadius.circular(SolarisRadius.full),
                ),
              ),
            ),
            if (i < 3) const SizedBox(width: SolarisSpacing.s1),
          ],
          if (words != null) ...[
            const SizedBox(width: SolarisSpacing.s3),
            Text(
              words.toUpperCase(),
              style: context.type.monoS.copyWith(color: color),
            ),
          ],
        ],
      ),
    );
  }
}

/// One status line under a field: its icon and words in the tone's colour.
class _Note extends StatelessWidget {
  const _Note({required this.note});

  final FieldNote note;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final (icon, color) = switch (note.tone) {
      FieldNoteTone.ok => (Symbols.check_circle_rounded, colors.successText),
      FieldNoteTone.pending => (Symbols.info_rounded, colors.textSecondary),
      FieldNoteTone.warn => (Symbols.warning_rounded, colors.warningText),
      FieldNoteTone.error => (Symbols.error_rounded, colors.dangerText),
    };
    return Semantics(
      liveRegion: true,
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Padding(
            padding: const EdgeInsets.only(top: 1),
            child: Icon(icon, size: 16, color: color),
          ),
          const SizedBox(width: SolarisSpacing.s1 + 2),
          Expanded(
            child: Text(
              note.text,
              style: context.type.labelM.copyWith(
                color: color,
                fontWeight: FontWeight.w400,
              ),
            ),
          ),
        ],
      ),
    );
  }
}
