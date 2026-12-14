import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'verification_parts.dart';

const _id = ScreenIds.verifiedForm;

/// The server's limits (identity `verification::domain`), checked here first.
const _descriptionMin = 20;
const _descriptionMax = 1000;

int _chars(String text) => text.runes.length;

/// An https address with a host and no user part, as the server accepts it.
bool _isWebLink(String text) {
  if (text.contains(RegExp(r'\s')) ||
      !text.toLowerCase().startsWith('https://')) {
    return false;
  }
  final uri = Uri.tryParse(text);
  return uri != null &&
      uri.scheme == 'https' &&
      uri.host.contains('.') &&
      uri.userInfo.isEmpty;
}

/// The application form (M-VERIFIED-03, FR-03.1). After a rejection or a removed tick,
/// [previous] fills in the last answers, and a rejection's card stays above the form.
class VerificationForm extends StatefulWidget {
  const VerificationForm({
    super.key,
    required this.previous,
    required this.onCancel,
    required this.onSent,
    required this.onConflict,
  });

  final MyApplication? previous;
  final VoidCallback onCancel;
  final ValueChanged<MyApplication> onSent;

  /// Already verified or pending (another device): read the status again.
  final VoidCallback onConflict;

  @override
  State<VerificationForm> createState() => _VerificationFormState();
}

class _VerificationFormState extends State<VerificationForm> {
  late AccountType? _type = widget.previous?.accountType;
  late final _description = TextEditingController(
    text: widget.previous?.description ?? '',
  );
  late final _link = TextEditingController(text: widget.previous?.link ?? '');
  String? _typeError;
  String? _descriptionError;
  String? _linkError;
  bool _sending = false;

  /// `null` for no failure, '' for a failed connection, or the server's message.
  String? _failure;

  @override
  void initState() {
    super.initState();
    _description.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _description.dispose();
    _link.dispose();
    super.dispose();
  }

  bool _check() {
    final length = _chars(_description.text.trim());
    setState(() {
      _typeError = _type == null ? 'Choose the kind of account.' : null;
      _descriptionError = length == 0
          ? 'Tell us a little about the account. This field is required.'
          : length < _descriptionMin
          ? 'Write at least $_descriptionMin characters.'
          : length > _descriptionMax
          ? 'Write at most $_descriptionMax characters.'
          : null;
      _linkError = _isWebLink(_link.text.trim())
          ? null
          : 'Enter a full web address, like https://example.com';
      _failure = null;
    });
    return _typeError == null &&
        _descriptionError == null &&
        _linkError == null;
  }

  Future<void> _send() async {
    final type = _type;
    if (!_check() || type == null) return;
    setState(() => _sending = true);
    final api = AppScope.of(context).api;
    try {
      final app = await api.verification.apply(
        body: ApplicationForm(
          accountType: type,
          description: _description.text.trim(),
          link: _link.text.trim(),
        ),
      );
      if (mounted) widget.onSent(app);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() => _sending = false);
      if (failure.code == 'conflict') {
        widget.onConflict();
      } else if (failure.status == 422 || failure.status == 429) {
        setState(() => _failure = failure.message);
      } else {
        setState(() => _failure = '');
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    final previous = widget.previous;
    return TestId(
      _id,
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (previous != null &&
                previous.status == VerificationStatus.rejected) ...[
              StatusCard(app: previous, compact: true),
              const SizedBox(height: SolarisSpacing.s6),
            ],
            const Eyebrow(),
            const SizedBox(height: SolarisSpacing.s1),
            Semantics(
              header: true,
              label: 'Apply for the blue tick',
              excludeSemantics: true,
              child: Text('APPLY FOR THE BLUE TICK', style: text.displaySmall),
            ),
            const SectionTitle('Account type'),
            for (final (type, name, label, description) in accountTypes) ...[
              TypeCard(
                id: '$_id.type.$name',
                label: label,
                description: description,
                selected: _type == type,
                onTap: () => setState(() {
                  _type = type;
                  _typeError = null;
                }),
              ),
              const SizedBox(height: SolarisSpacing.s2),
            ],
            if (_typeError case final error?)
              Text(
                error,
                style: text.bodySmall?.copyWith(color: palette.dangerText),
              ),
            const SizedBox(height: SolarisSpacing.s4),
            TestId(
              '$_id.description',
              child: TextField(
                controller: _description,
                minLines: 3,
                maxLines: 6,
                textInputAction: TextInputAction.newline,
                decoration: InputDecoration(
                  labelText: 'Description',
                  errorText: _descriptionError,
                  errorMaxLines: 2,
                  counterText:
                      '${_chars(_description.text)} / $_descriptionMax',
                ),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            TestId(
              '$_id.link',
              child: TextField(
                controller: _link,
                keyboardType: TextInputType.url,
                autocorrect: false,
                decoration: InputDecoration(
                  labelText: 'Supporting link',
                  errorText: _linkError,
                ),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Text(
              'The Solaris team reviews each application by hand and may open your link.',
              style: text.bodySmall?.copyWith(color: palette.textSecondary),
            ),
            if (_failure case final failure?) ...[
              const SizedBox(height: SolarisSpacing.s4),
              TestId(
                '$_id.error',
                child: Semantics(
                  liveRegion: true,
                  child: Container(
                    padding: const EdgeInsets.all(SolarisSpacing.s3),
                    decoration: BoxDecoration(
                      color: palette.dangerContainer,
                      borderRadius: BorderRadius.circular(SolarisRadius.m),
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: failure.isEmpty
                          ? [
                              Text(
                                "Couldn't send your application",
                                style: text.titleSmall?.copyWith(
                                  color: palette.dangerText,
                                ),
                              ),
                              Text(
                                'Your answers are kept. Check your connection and try again.',
                                style: text.bodySmall,
                              ),
                            ]
                          : [Text(failure, style: text.bodyMedium)],
                    ),
                  ),
                ),
              ),
            ],
            const SizedBox(height: SolarisSpacing.s6),
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              children: [
                TestId(
                  '$_id.cancel',
                  child: OutlinedButton(
                    onPressed: _sending ? null : widget.onCancel,
                    child: const Text('Cancel'),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s3),
                TestId(
                  '$_id.send',
                  child: FilledButton(
                    onPressed: _sending ? null : _send,
                    child: Text(_sending ? 'Sending' : 'Send application'),
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
