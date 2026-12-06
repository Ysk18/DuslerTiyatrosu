/// API answers about the caller's account, shaped like `Me` and `TokenResponse` in
/// `contracts/openapi.json`.
library;

Map<String, Object?> meJson({
  String username = 'ece',
  String email = 'ece@solaris.test',
  String role = 'user',
  bool hasPassword = true,
  String country = 'TR',
  String? googleEmail,
}) => {
  'id': '0193a5d2-0000-7000-8000-000000000001',
  'email': email,
  'username': username,
  'role': role,
  'has_password': hasPassword,
  'google_linked': googleEmail != null,
  'google_email': googleEmail,
  'passkey_count': 0,
  'created_at': '2026-11-20T10:00:00Z',
  'country': country,
};

Map<String, Object?> tokenJson({
  String access = 'access-1',
  String? refresh = 'refresh-1',
  Map<String, Object?>? user,
}) => {
  'access_token': access,
  'token_type': 'Bearer',
  'expires_in': 900,
  'refresh_token': ?refresh,
  'user': user ?? meJson(),
};

/// `POST /api/auth/google`: a [tokenJson] with `created`.
Map<String, Object?> googleTokenJson({
  bool created = false,
  Map<String, Object?>? user,
}) => {...tokenJson(user: user), 'created': created};
