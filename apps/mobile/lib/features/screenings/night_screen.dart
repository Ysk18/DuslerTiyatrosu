import 'dart:async';

import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/screen_ids.dart';
import '../../core/live/live_connection.dart';
import '../../design/design.dart';
import 'data.dart';
import 'night_detail.dart';
import 'night_result.dart';
import 'parts.dart';
import 'vote_screen.dart';

/// Which part of a Movie Night a route asks for; [auto] follows the night's state.
enum NightView { auto, vote, result, countdown, live }

/// A Movie Night (`/movie-nights/:id` and its `vote`, `result`, `countdown`, `live` routes):
/// loads the night and its room, follows live updates and shows the screen for its state —
/// the detail while voting or cancelled (M-NIGHT-03), swipe voting (M-NIGHT-04), the result or
/// the creator's pick (M-NIGHT-05), the countdown (M-NIGHT-06) and the live night (M-NIGHT-07).
/// A night the user cannot see is "Nothing here" (`404`), never a reason.
class NightScreen extends StatefulWidget {
  const NightScreen({
    super.key,
    required this.nightId,
    this.view = NightView.auto,
  });

  final String nightId;
  final NightView view;

  @override
  State<NightScreen> createState() => _NightScreenState();
}

class _NightScreenState extends State<NightScreen>
    with LiveUpdates<NightScreen> {
  api.MovieNight? _night;
  RoomContext? _room;
  Object? _error;
  Timer? _clock;
  DateTime _now = DateTime.now();
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      unawaited(_load());
      _clock = Timer.periodic(const Duration(seconds: 30), (_) {
        if (mounted) setState(() => _now = DateTime.now());
      });
    }
  }

  @override
  void dispose() {
    _clock?.cancel();
    super.dispose();
  }

  @override
  void onLiveFrame(LiveFrame frame) {
    if (frame.type == 'screenings.night_updated' &&
        frame.object?['id'] == widget.nightId) {
      unawaited(_load());
    }
  }

  @override
  void onLiveResync() => unawaited(_load());

  /// Reads the night. With [asked] (a pull to refresh, my own action) a failure is said; a
  /// night that is gone for me is "Nothing here", also when it was on the screen.
  Future<void> _load({bool asked = false}) async {
    final scope = AppScope.of(context);
    try {
      final night = await scope.api.screenings.movieNight(id: widget.nightId);
      if (!mounted) return;
      setState(() {
        _night = night;
        _error = null;
        _now = DateTime.now();
      });
      if (_room == null) {
        try {
          final room = await loadRoom(scope, night.room);
          if (mounted) setState(() => _room = room);
        } on Object {
          // The night still shows; the line names no room.
        }
      }
    } on Object catch (error) {
      if (!mounted) return;
      setState(() {
        _error = error;
        if (isNotFound(error)) _night = null;
      });
      if (asked && _night != null) {
        showToast(context, failureText(error), kind: ToastKind.error);
      }
    }
  }

  /// A change answered with the night ([fresh]) or that needs a reload.
  Future<void> _changed([api.MovieNight? fresh]) async {
    if (fresh != null) {
      setState(() => _night = fresh);
      return;
    }
    await _load(asked: true);
  }

  String get _routeId => switch (widget.view) {
    NightView.vote => ScreenIds.swipeVoting,
    NightView.result => ScreenIds.nightResult,
    NightView.countdown => ScreenIds.nightCountdown,
    NightView.live => ScreenIds.liveNight,
    NightView.auto => ScreenIds.movieNight,
  };

  @override
  Widget build(BuildContext context) {
    final night = _night;
    final error = _error;
    if (night == null) {
      if (error != null && isNotFound(error)) {
        return ScreeningsNotFound(id: _routeId, title: 'Movie Night');
      }
      return SolarisScaffold(
        id: _routeId,
        appBar: SolarisAppBar(id: _routeId, title: 'Movie Night'),
        body: error == null
            ? const ScreeningsSkeleton()
            : ErrorState(
                id: '$_routeId.error',
                inline: true,
                text: failureText(error),
                onRetry: () {
                  setState(() => _error = null);
                  unawaited(_load());
                },
              ),
      );
    }
    final page = NightPage(
      night: night,
      room: _room,
      now: _now,
      onChanged: _changed,
    );
    final decided =
        night.state == api.NightState.scheduled ||
        night.state == api.NightState.live ||
        night.state == api.NightState.ended;
    switch (widget.view) {
      case NightView.vote when night.me.participant && votingOpen(night, _now):
        return VoteScreen(page: page);
      case NightView.countdown when night.state == api.NightState.scheduled:
        return CountdownScreen(page: page);
      case NightView.live when night.state == api.NightState.live:
        return LiveNightScreen(page: page);
      case NightView.result || NightView.countdown || NightView.live
          when decided || night.state == api.NightState.awaitingPick:
        return ResultScreen(page: page);
      default:
        break;
    }
    return switch (night.state) {
      api.NightState.live => LiveNightScreen(page: page),
      api.NightState.awaitingPick ||
      api.NightState.scheduled ||
      api.NightState.ended => ResultScreen(page: page),
      _ => NightDetail(page: page),
    };
  }
}

/// What every Movie Night screen gets: the night, its room, the time and how to report a
/// change ([onChanged] with the night the API answered, or nothing to reload).
class NightPage {
  const NightPage({
    required this.night,
    required this.room,
    required this.now,
    required this.onChanged,
  });

  final api.MovieNight night;
  final RoomContext? room;
  final DateTime now;
  final Future<void> Function([api.MovieNight? fresh]) onChanged;

  /// "Movie Night · Slow Cinema Club".
  String get subtitle =>
      room == null ? 'Movie Night' : 'Movie Night · ${room!.label}';
}
