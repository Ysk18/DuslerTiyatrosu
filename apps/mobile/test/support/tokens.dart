import 'dart:convert';

/// An access token shaped like the API's (a JWT) that expires [after] from now. Only its `exp`
/// matters to the app; the signature is not checked on the phone.
String jwtExpiringIn(Duration after) {
  String part(Object value) =>
      base64Url.encode(utf8.encode(jsonEncode(value))).replaceAll('=', '');
  final exp = DateTime.now().add(after).millisecondsSinceEpoch ~/ 1000;
  return '${part({'alg': 'HS256', 'typ': 'JWT'})}.${part({'sub': 'u', 'exp': exp})}.signature';
}
