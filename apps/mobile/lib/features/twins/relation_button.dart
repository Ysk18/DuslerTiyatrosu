import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/chat/models/open_conversation_request.dart';
import '../../api/generated/matches/models/match_request_result.dart';
import '../../api/generated/matches/models/new_match_request.dart';
import '../../api/generated/matches/models/relation.dart';
import '../../api/generated/matches/models/user_card.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';

/// Where the viewer stands with [user], with the action for it (`C-RELATION-BUTTON`, FR-09.4):
/// Send request · Request sent (withdraw) · Accept / Decline · Message. Withdraw and Decline
/// ask first; the other user is never told. Message opens the private conversation (FR-11.12),
/// as does the matched moment, which can also visit their cinema. [onChanged] gets the new
/// relation after a call succeeded, and the shown one after a `409` (it is out of date: the
/// screen reloads). Same behaviour and texts as the web button (#94).
class RelationButton extends StatefulWidget {
  const RelationButton({
    super.key,
    required this.user,
    required this.relation,
    required this.onChanged,
  });

  final UserCard user;
  final Relation relation;
  final ValueChanged<Relation> onChanged;

  @override
  State<RelationButton> createState() => _RelationButtonState();
}

class _RelationButtonState extends State<RelationButton> {
  late Relation _relation = widget.relation;
  bool _busy = false;
  String? _failure;

  @override
  void didUpdateWidget(RelationButton oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.relation != widget.relation) {
      // The screen read the lists again: the old failure no longer applies.
      _relation = widget.relation;
      _failure = null;
    }
  }

  String get _name => widget.user.username;

  /// Runs [call]. [goneText] is for an answer to a request: `404` then means the request is gone
  /// (withdrawn, UI-182), so the text is a toast, the row returns to "Send request" and the
  /// screen reads its lists again.
  Future<void> _run(
    Future<Relation> Function() call, {
    String? goneText,
  }) async {
    setState(() {
      _busy = true;
      _failure = null;
    });
    try {
      final next = await call();
      if (!mounted) return;
      setState(() => _relation = next);
      if (next == Relation.matched) {
        final choice = await _showMatched();
        if (!mounted) return;
        switch (choice) {
          case _Moment.message:
            await _message(fromMoment: true);
          case _Moment.cinema:
            unawaited(context.push(Routes.cinema(_name)));
          case null:
            break;
        }
      }
      widget.onChanged(next);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      if (failure.code == 'not_found' && goneText != null) {
        ScaffoldMessenger.of(context)
          ..hideCurrentSnackBar()
          ..showSnackBar(SnackBar(content: Text(goneText)));
        setState(() => _relation = Relation.none);
        widget.onChanged(Relation.none);
        return;
      }
      setState(() => _failure = _failureText(failure));
      if (failure.code == 'conflict') widget.onChanged(_relation);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  /// Opens the private conversation with the match: the existing one or a new one. From the
  /// matched moment a failure is also a toast: the screen reloads on the match next, and a
  /// Requests row with its text can leave the list at once.
  Future<void> _message({bool fromMoment = false}) async {
    final api = AppScope.of(context).api;
    setState(() {
      _busy = true;
      _failure = null;
    });
    try {
      final membership = await api.chat.openConversation(
        body: OpenConversationRequest(userId: widget.user.id),
      );
      if (!mounted) return;
      unawaited(context.push(Routes.roomOf(membership.room)));
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      final text = switch (failure.code) {
        // "... while one of you is in 100 rooms."
        'conflict' => failure.message,
        'not_found' => "This person isn't available.",
        _ => 'Something went wrong. Please try again in a moment.',
      };
      setState(() => _failure = text);
      if (fromMoment) {
        ScaffoldMessenger.of(context)
          ..hideCurrentSnackBar()
          ..showSnackBar(SnackBar(content: Text(text)));
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  String _failureText(ApiError error) => switch (error.code) {
    'conflict' =>
      "You've already sent $_name a request, or you're already matched.",
    'rate_limited' =>
      "You've sent a lot of match requests today. Try again later.",
    'not_found' => "This person isn't available.",
    _ => 'Something went wrong. Please try again in a moment.',
  };

  Future<void> _send() => _run(() async {
    final answer = await AppScope.of(context).api.matches
        .sendRequest(body: NewMatchRequest(userId: widget.user.id));
    return answer.outcome == MatchRequestResult.matched
        ? Relation.matched
        : Relation.requestSent;
  });

  Future<void> _withdraw() async {
    final api = AppScope.of(context).api;
    final confirmed = await _confirm(
      id: '${ScreenIds.twins}.withdraw-confirmation',
      title: 'Withdraw your request?',
      text: "$_name won't be told. You can send a new request any time.",
      action: 'Withdraw',
    );
    if (!confirmed) return;
    await _run(() async {
      await api.matches.withdrawRequest(userId: widget.user.id);
      return Relation.none;
    });
  }

  Future<void> _accept() => _run(() async {
    await AppScope.of(context).api.matches
        .approveRequest(userId: widget.user.id);
    return Relation.matched;
  }, goneText: _goneText);

  static const _goneText = 'This request is no longer available.';

  Future<void> _decline() async {
    final api = AppScope.of(context).api;
    final confirmed = await _confirm(
      id: '${ScreenIds.twins}.decline-confirmation',
      title: "Decline $_name's request?",
      text: "$_name won't be told. You can still send them a request later.",
      action: 'Decline',
    );
    if (!confirmed) return;
    await _run(() async {
      await api.matches.declineRequest(userId: widget.user.id);
      return Relation.none;
    }, goneText: _goneText);
  }

  /// M-TWINS-02.withdraw-confirmation / .decline-confirmation: a neutral sheet, since both are
  /// safe and silent.
  Future<bool> _confirm({
    required String id,
    required String title,
    required String text,
    required String action,
  }) async {
    final answer = await showModalBottomSheet<bool>(
      context: context,
      builder: (sheet) => TestId(
        id,
        child: _Sheet(
          title: title,
          text: text,
          buttons: [
            TestId(
              '$id.confirm',
              child: OutlinedButton(
                onPressed: () => Navigator.pop(sheet, true),
                child: Text(action),
              ),
            ),
            TestId(
              '$id.keep',
              child: OutlinedButton(
                onPressed: () => Navigator.pop(sheet, false),
                child: const Text('Keep request'),
              ),
            ),
          ],
        ),
      ),
    );
    return answer ?? false;
  }

  /// M-TWINS-02.accepted-matched-moment: Message / Visit cinema, or close it.
  Future<_Moment?> _showMatched() => showModalBottomSheet<_Moment>(
    context: context,
    builder: (sheet) => TestId(
      '${ScreenIds.twins}.accepted-matched-moment',
      child: _Sheet(
        title: "You're matched with $_name",
        text:
            "You can message each other now, and you'll see what $_name "
            'shares with matches.',
        buttons: [
          TestId(
            '${ScreenIds.twins}.accepted-matched-moment.message',
            child: FilledButton.icon(
              onPressed: () => Navigator.pop(sheet, _Moment.message),
              icon: const Icon(Icons.chat_outlined),
              label: const Text('Message'),
            ),
          ),
          TestId(
            '${ScreenIds.twins}.accepted-matched-moment.visit-cinema',
            child: OutlinedButton.icon(
              onPressed: () => Navigator.pop(sheet, _Moment.cinema),
              icon: const Icon(Icons.theaters_outlined),
              label: const Text('Visit cinema'),
            ),
          ),
          TestId(
            '${ScreenIds.twins}.accepted-matched-moment.close',
            child: TextButton(
              onPressed: () => Navigator.pop(sheet),
              child: const Text('Close'),
            ),
          ),
        ],
      ),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final buttons = switch (_relation) {
      Relation.none => [
        _button(
          'send',
          'Send request',
          'Send match request to $_name',
          _send,
          primary: true,
        ),
      ],
      Relation.requestSent => [
        _button(
          'withdraw',
          'Request sent',
          'Request sent to $_name. Withdraw',
          _withdraw,
        ),
      ],
      Relation.requestReceived => [
        _button(
          'accept',
          'Accept',
          'Accept match request from $_name',
          _accept,
          primary: true,
        ),
        _button(
          'decline',
          'Decline',
          'Decline match request from $_name',
          _decline,
        ),
      ],
      Relation.matched => [
        _button('message', 'Message', 'Message $_name', _message),
      ],
    };
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        Wrap(spacing: 8, children: buttons),
        if (_failure case final failure?)
          Padding(
            padding: const EdgeInsets.only(top: 4),
            child: Text(
              failure,
              textAlign: TextAlign.end,
              style: Theme.of(context).textTheme.bodySmall
                  ?.copyWith(color: context.palette.dangerText),
            ),
          ),
      ],
    );
  }

  Widget _button(
    String element,
    String label,
    String semantics,
    VoidCallback onPressed, {
    bool primary = false,
  }) {
    final action = _busy ? null : onPressed;
    final text = Semantics(
      label: semantics,
      excludeSemantics: true,
      child: Text(label),
    );
    return TestId(
      'C-RELATION-BUTTON.$element',
      child: primary
          ? FilledButton(onPressed: action, child: text)
          : OutlinedButton(onPressed: action, child: text),
    );
  }
}

/// What the user chose in the matched moment.
enum _Moment { message, cinema }

class _Sheet extends StatelessWidget {
  const _Sheet({
    required this.title,
    required this.text,
    required this.buttons,
  });

  final String title;
  final String text;
  final List<Widget> buttons;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context).textTheme;
    return SafeArea(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(title, style: theme.headlineSmall),
            const SizedBox(height: 8),
            Text(text, style: theme.bodyMedium),
            const SizedBox(height: 16),
            for (final button in buttons)
              Padding(padding: const EdgeInsets.only(top: 8), child: button),
          ],
        ),
      ),
    );
  }
}
