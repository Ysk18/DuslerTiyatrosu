import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'parts.dart';

const _id = ScreenIds.region;

/// M-SETTINGS-02 Region (FR-05.10): the country of "Where to watch", saved on the account with
/// `PATCH /api/users/me/country`. It lists the countries the API accepts, read from
/// `GET /api/users/countries` (BG-ID-07: every TMDB watch-provider region; the first eight until
/// it answers), Turkey first as the default of every account; the search filters them by name.
/// The flags are the design's placeholders (a tile with the country code): the app has no flag
/// assets.
class RegionScreen extends StatefulWidget {
  const RegionScreen({super.key});

  @override
  State<RegionScreen> createState() => _RegionScreenState();
}

class _RegionScreenState extends State<RegionScreen> {
  final _search = TextEditingController();
  String? _saving;
  bool _loaded = false;
  List<(String, String)> _countries = countries;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_loaded) {
      _loaded = true;
      if (AppScope.of(context).session.me == null) unawaited(loadMe(context));
      unawaited(
        loadCountries(context).then((list) {
          if (list != null && mounted) setState(() => _countries = list);
        }),
      );
    }
  }

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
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
      showToast(context, 'Saved.');
    } on DioException catch (error) {
      if (!mounted) return;
      showToast(context, ApiError.from(error).message, kind: ToastKind.error);
    } finally {
      if (mounted) setState(() => _saving = null);
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final session = AppScope.of(context).session;
    final query = _search.text.trim().toLowerCase();
    final shown = [
      for (final entry in _countries)
        if (query.isEmpty ||
            entry.$2.toLowerCase().contains(query) ||
            entry.$1.toLowerCase() == query)
          entry,
    ];
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: 'Region',
        leading: AppBarLeading.back,
        onBack: () => leaveTo(context, Paths.settings),
      ),
      body: ListenableBuilder(
        listenable: session,
        builder: (context, _) {
          final current = session.me?.country;
          return Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(
                'Your country decides what "Where to watch" shows on every film page.',
                style: type.bodyM.copyWith(color: colors.textSecondary),
              ),
              const SizedBox(height: SolarisSpacing.s4),
              SolarisTextField(
                id: '$_id.search',
                controller: _search,
                label: 'Search countries',
                hint: 'Search countries',
                kind: TextFieldKind.search,
                onChanged: (_) => setState(() {}),
              ),
              const SizedBox(height: SolarisSpacing.s3),
              if (shown.isEmpty)
                EmptyState(
                  id: '$_id.no-match',
                  icon: Symbols.search_off_rounded,
                  title: 'No country matches “${_search.text.trim()}”',
                  text: 'Check the spelling.',
                ),
              for (final (index, (code, name)) in shown.indexed) ...[
                if (index > 0)
                  Divider(height: 1, thickness: 1, color: colors.outlineSubtle),
                _CountryRow(
                  id: '$_id.country-${code.toLowerCase()}',
                  code: code,
                  name: name,
                  selected: code == current,
                  saving: _saving == code,
                  onTap: () => _pick(code),
                ),
              ],
            ],
          );
        },
      ),
    );
  }
}

class _CountryRow extends StatelessWidget {
  const _CountryRow({
    required this.id,
    required this.code,
    required this.name,
    required this.selected,
    required this.saving,
    required this.onTap,
  });

  final String id;
  final String code;
  final String name;
  final bool selected;
  final bool saving;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return withTestId(
      id,
      Semantics(
        selected: selected,
        button: true,
        child: Material(
          color: selected ? colors.surface1 : Colors.transparent,
          borderRadius: BorderRadius.circular(SolarisRadius.m),
          child: InkWell(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            onTap: onTap,
            child: ConstrainedBox(
              constraints: const BoxConstraints(minHeight: 52),
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s2,
                ),
                child: Row(
                  children: [
                    // The flag's placeholder: the country code on a tile.
                    ExcludeSemantics(
                      child: Container(
                        width: 28,
                        height: 20,
                        alignment: Alignment.center,
                        decoration: BoxDecoration(
                          color: colors.surface2,
                          borderRadius: BorderRadius.circular(SolarisRadius.xs),
                        ),
                        child: Text(
                          code,
                          style: type.monoS.copyWith(
                            color: colors.textTertiary,
                            fontSize: type.monoS.fontSize! * 0.75,
                          ),
                        ),
                      ),
                    ),
                    const SizedBox(width: SolarisSpacing.s3),
                    Expanded(
                      child: Text(
                        name,
                        style: type.bodyL.copyWith(color: colors.textPrimary),
                      ),
                    ),
                    if (code == 'TR')
                      const Pill(text: 'DEFAULT', semanticsLabel: 'Default'),
                    if (saving)
                      const Padding(
                        padding: EdgeInsets.only(left: SolarisSpacing.s2),
                        child: SizedBox.square(
                          dimension: 18,
                          child: CircularProgressIndicator(strokeWidth: 2),
                        ),
                      )
                    else if (selected)
                      Padding(
                        padding: const EdgeInsets.only(left: SolarisSpacing.s2),
                        child: Icon(
                          Symbols.check_rounded,
                          color: colors.accentText,
                        ),
                      ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
