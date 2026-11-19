/// The two tokens of a mobile session (ADR 0013).
class Tokens {
  const Tokens({required this.accessToken, required this.refreshToken});

  final String accessToken;
  final String refreshToken;
}

/// Where the tokens are kept between app starts.
abstract interface class TokenStore {
  Future<Tokens?> read();
  Future<void> write(Tokens tokens);
  Future<void> clear();
}

/// Keeps the tokens in memory only; for tests.
class MemoryTokenStore implements TokenStore {
  MemoryTokenStore([Tokens? tokens]);

  @override
  Future<Tokens?> read() => throw UnimplementedError();

  @override
  Future<void> write(Tokens tokens) => throw UnimplementedError();

  @override
  Future<void> clear() => throw UnimplementedError();
}
