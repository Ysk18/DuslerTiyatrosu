import 'dart:async';

import 'package:solaris/core/live/live_connection.dart';

/// A socket the test drives: [say] sends a frame, [end] closes it from the server's side.
class FakeSocket implements LiveSocket {
  final _frames = StreamController<Object?>();
  int? _code;

  /// The code the app closed it with, if it did.
  int? closedWith;

  @override
  Stream<Object?> get messages => _frames.stream;

  @override
  int? get closeCode => _code;

  @override
  Future<void> close(int code) async {
    closedWith = code;
    _code = code;
    await _frames.close();
  }

  void say(Object? text) => _frames.add(text);

  void end([int? code]) {
    _code = code;
    unawaited(_frames.close());
  }
}
