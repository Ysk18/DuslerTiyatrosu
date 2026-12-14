// Writes lib/theme/tokens.g.dart from the design token file.
//
//   dart run tool/generate_tokens.dart            write the file
//   dart run tool/generate_tokens.dart --check    exit 1 if the file is out of date (CI)
//   dart run tool/generate_tokens.dart --tokens <path>   use another token file
//
// Run from apps/mobile.
import 'dart:convert';
import 'dart:io';

import 'tokens.dart';

const _defaultTokens = '../../design/tokens/solaris.tokens.json';
const _target = 'lib/theme/tokens.g.dart';

Future<void> main(List<String> args) async {
  final check = args.contains('--check');
  final at = args.indexOf('--tokens');
  final tokensPath = at >= 0 && at + 1 < args.length
      ? args[at + 1]
      : _defaultTokens;

  final tokensFile = File(tokensPath);
  if (!tokensFile.existsSync()) {
    stderr.writeln('Token file not found: $tokensPath');
    exit(2);
  }
  final tokens =
      jsonDecode(await tokensFile.readAsString()) as Map<String, Object?>;

  final temp = await Directory.systemTemp.createTemp('solaris_tokens');
  try {
    final generated = File('${temp.path}/tokens.g.dart');
    await generated.writeAsString(generateTokens(tokens));
    final format = await Process.run('dart', ['format', generated.path]);
    if (format.exitCode != 0) {
      stderr.write(format.stderr);
      exit(1);
    }
    final source = await generated.readAsString();
    final target = File(_target);

    if (check) {
      if (!target.existsSync() || await target.readAsString() != source) {
        stderr.writeln(
          '$_target is out of date. Run `dart run tool/generate_tokens.dart`.',
        );
        exit(1);
      }
      stdout.writeln('$_target is up to date.');
      return;
    }
    await target.parent.create(recursive: true);
    await target.writeAsString(source);
    stdout.writeln('Wrote $_target.');
  } finally {
    await temp.delete(recursive: true);
  }
}
