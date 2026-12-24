import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/data_changes.dart';
import 'package:solaris/core/api/api_client.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

class _Screen extends StatefulWidget {
  const _Screen(this.seen);

  final List<Set<DataChange>> seen;

  @override
  State<_Screen> createState() => _ScreenState();
}

class _ScreenState extends State<_Screen> with OnDataChange<_Screen> {
  @override
  void onDataChanged(Set<DataChange> changes) => widget.seen.add(changes);

  @override
  Widget build(BuildContext context) => const Scaffold();
}

void main() {
  test('which requests change what', () {
    DataChange? of(String method, String path) =>
        DataChanges.changeOf(method, path);
    expect(of('GET', '/api/ratings/27205'), isNull);
    expect(
      of('PUT', '/api/ratings/27205'),
      const DataChange(DataKind.film, '27205'),
    );
    expect(
      of('DELETE', '/api/watchlist/7'),
      const DataChange(DataKind.film, '7'),
    );
    expect(of('POST', '/api/diary'), const DataChange(DataKind.film));
    expect(of('DELETE', '/api/diary/e1'), const DataChange(DataKind.film));
    expect(of('POST', '/api/lists'), const DataChange(DataKind.list));
    expect(
      of('DELETE', '/api/lists/l1/films/7'),
      const DataChange(DataKind.list, 'l1'),
    );
    expect(
      of('PUT', '/api/users/me/blocks/u1'),
      const DataChange(DataKind.block, 'u1'),
    );
    expect(
      of('PATCH', '/api/users/me/username'),
      const DataChange(DataKind.account),
    );
    expect(of('POST', '/api/auth/login'), isNull);
    expect(of('POST', '/api/rooms/r1/messages'), isNull);
    expect(const DataChange(DataKind.film, '7').concernsFilm(8), isFalse);
    expect(const DataChange(DataKind.film).concernsFilm(8), isTrue);
  });

  testWidgets('a covered screen hears once, when it is shown again', (
    tester,
  ) async {
    final changes = DataChanges();
    final seen = <Set<DataChange>>[];
    await tester.pumpWidget(
      AppScope(
        session: SessionController(MemoryTokenStore()),
        api: SolarisApi(createBaseDio(baseUrl: 'http://api.test')),
        changes: changes,
        child: MaterialApp(home: _Screen(seen)),
      ),
    );
    // Its own change, while visible: it knows.
    changes.announce(const DataChange(DataKind.film, '1'));
    await tester.pumpAndSettle();
    expect(seen, isEmpty);

    final navigator = tester.state<NavigatorState>(find.byType(Navigator));
    navigator.push(MaterialPageRoute<void>(builder: (_) => const Scaffold()));
    await tester.pumpAndSettle();
    changes
      ..announce(const DataChange(DataKind.film, '2'))
      ..announce(const DataChange(DataKind.film, '2'))
      ..announce(const DataChange(DataKind.block, 'u1'));
    await tester.pumpAndSettle();
    expect(seen, isEmpty);

    navigator.pop();
    await tester.pumpAndSettle();
    expect(seen, [
      {
        const DataChange(DataKind.film, '2'),
        const DataChange(DataKind.block, 'u1'),
      },
    ]);
  });
}
