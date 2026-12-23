/// Saves the last value the user chose, one request at a time: a value chosen while another is
/// on its way waits for the answer, and only the newest waiting one is sent. The server
/// therefore ends on what the screen shows, however quickly the user taps.
class LatestSave<T> {
  LatestSave(this._send);

  final Future<void> Function(T value) _send;
  bool _running = false;
  late T _wanted;

  /// Saves [value], [saved] being what the server holds when nothing is on its way. The call
  /// that starts the work answers with what the server holds in the end and the error of the
  /// last attempt; a call that joined a running one answers `null`: the first speaks for both.
  Future<({T saved, Object? error})?> save(T value, {required T saved}) async {
    _wanted = value;
    if (_running) return null;
    _running = true;
    var held = saved;
    try {
      while (true) {
        final next = _wanted;
        try {
          await _send(next);
          held = next;
        } on Object catch (error) {
          if (_wanted == next) return (saved: held, error: error);
        }
        if (_wanted == held) return (saved: held, error: null);
      }
    } finally {
      _running = false;
    }
  }
}
