import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/users/models/change_country_request.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'account_parts.dart';

const _id = ScreenIds.region;

/// M-SETTINGS-02 Region (FR-05.10): the country of "Where to watch", saved on the account with
/// `PATCH /api/users/me/country`. It lists the countries the API accepts (not the design's
/// placeholder list); Turkey is the default of every account.
class RegionScreen extends StatefulWidget {
  const RegionScreen({super.key});

  @override
  State<RegionScreen> createState() => _RegionScreenState();
}

class _RegionScreenState extends State<RegionScreen> {
  String? _saving;
  bool _loaded = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_loaded) {
      _loaded = true;
      if (AppScope.of(context).session.me == null) loadMe(context);
    }
  }

  Future<void> _pick(String code) async {
    if (_saving != null) return;
    final scope = AppScope.of(context);
    if (scope.session.me?.country == code) return;
    setState(() => _saving = code);
    try {
      final me = await scope.api.users.changeCountry(
        body: ChangeCountryRequest(country: code),
      );
      scope.session.updateMe(me);
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(const SnackBar(content: Text('Saved.')));
    } on DioException catch (error) {
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(ApiError.from(error).message)));
    } finally {
      if (mounted) setState(() => _saving = null);
    }
  }

  @override
  Widget build(BuildContext context) {
    final session = AppScope.of(context).session;
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(title: const Text('Region')),
        body: ListenableBuilder(
          listenable: session,
          builder: (context, _) {
            final current = session.me?.country;
            return ListView(
              children: [
                Padding(
                  padding: const EdgeInsets.all(SolarisSpacing.s4),
                  child: Text(
                    'Your country decides what "Where to watch" shows on every film page.',
                    style: text.bodyMedium?.copyWith(
                      color: palette.textSecondary,
                    ),
                  ),
                ),
                for (final (code, name) in countries)
                  TestId(
                    '$_id.country-${code.toLowerCase()}',
                    child: ListTile(
                      selected: code == current,
                      selectedColor: palette.textPrimary,
                      selectedTileColor: palette.surface2,
                      title: Text(name),
                      subtitle: code == 'TR' ? const Text('Default') : null,
                      trailing: _saving == code
                          ? const SizedBox.square(
                              dimension: SolarisSpacing.s5,
                              child: CircularProgressIndicator(strokeWidth: 2),
                            )
                          : code == current
                          ? Icon(Icons.check, color: palette.accentText)
                          : null,
                      onTap: () => _pick(code),
                    ),
                  ),
              ],
            );
          },
        ),
      ),
    );
  }
}
