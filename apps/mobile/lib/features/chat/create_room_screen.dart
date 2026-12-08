import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'chat_data.dart';

/// M-CHAT-04: a new room (FR-11.1). Public rooms need the blue tick (FR-03.6): the API refuses
/// them for other accounts, and the screen says so.
class CreateRoomScreen extends StatefulWidget {
  const CreateRoomScreen({super.key});

  @override
  State<CreateRoomScreen> createState() => _CreateRoomScreenState();
}

class _CreateRoomScreenState extends State<CreateRoomScreen> {
  static const _id = ScreenIds.createRoom;

  final _name = TextEditingController();
  final _description = TextEditingController();
  RoomKind _kind = RoomKind.private;
  String? _nameError;
  String? _error;
  bool _saving = false;

  @override
  void dispose() {
    _name.dispose();
    _description.dispose();
    super.dispose();
  }

  Future<void> _create() async {
    final name = _name.text.trim();
    final length = name.characters.length;
    if (length < ChatLimits.roomNameMin || length > ChatLimits.roomNameMax) {
      setState(
        () => _nameError =
            'A room name has ${ChatLimits.roomNameMin} to ${ChatLimits.roomNameMax} characters.',
      );
      return;
    }
    final description = _description.text.trim();
    final api = AppScope.of(context).api;
    setState(() {
      _saving = true;
      _nameError = null;
      _error = null;
    });
    try {
      final room = await api.chat.createRoom(
        body: NewRoom(
          kind: _kind,
          name: name,
          description: description.isEmpty ? null : description,
        ),
      );
      if (!mounted) return;
      context.pushReplacement(Routes.roomOf(room.id));
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _saving = false;
        if (failure.status == 403) {
          _error = 'Only verified accounts can create public rooms.';
        } else if (failure.status == 422) {
          _nameError = "This name can't be used: ${_reason(failure.message)}.";
        } else {
          _error = errorText(error);
        }
      });
    }
  }

  static String _reason(String message) => message.endsWith('.')
      ? message.substring(0, message.length - 1)
      : message;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(
          leading: TestId(
            '$_id.close',
            child: IconButton(
              icon: const Icon(Icons.close),
              tooltip: 'Close',
              onPressed: () => context.pop(),
            ),
          ),
          title: const Text('New room'),
          actions: [
            Padding(
              padding: const EdgeInsets.only(right: SolarisSpacing.s2),
              child: TestId(
                '$_id.create',
                child: FilledButton(
                  onPressed: _saving ? null : _create,
                  child: const Text('Create'),
                ),
              ),
            ),
          ],
        ),
        body: ListView(
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          children: [
            TestId(
              '$_id.name',
              child: TextField(
                controller: _name,
                autofocus: true,
                maxLength: ChatLimits.roomNameMax,
                textCapitalization: TextCapitalization.sentences,
                onChanged: (_) => setState(() => _nameError = null),
                decoration: InputDecoration(
                  labelText: 'Room name',
                  errorText: _nameError,
                  errorMaxLines: 3,
                ),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s3),
            TestId(
              '$_id.description',
              child: TextField(
                controller: _description,
                maxLength: ChatLimits.roomDescriptionMax,
                minLines: 2,
                maxLines: 4,
                textCapitalization: TextCapitalization.sentences,
                decoration: const InputDecoration(
                  labelText: 'Description (optional)',
                ),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Text('Who can join', style: theme.titleMedium),
            const SizedBox(height: SolarisSpacing.s2),
            RadioGroup<RoomKind>(
              groupValue: _kind,
              onChanged: (kind) => setState(() {
                _kind = kind ?? _kind;
                _error = null;
              }),
              child: Column(
                children: [
                  TestId(
                    '$_id.private',
                    child: const RadioListTile<RoomKind>(
                      value: RoomKind.private,
                      contentPadding: EdgeInsets.zero,
                      secondary: Icon(Icons.lock_outline),
                      title: Text('Private'),
                      subtitle: Text('People join with an invite code.'),
                    ),
                  ),
                  TestId(
                    '$_id.public',
                    child: const RadioListTile<RoomKind>(
                      value: RoomKind.public,
                      contentPadding: EdgeInsets.zero,
                      secondary: Icon(Icons.public),
                      title: Text('Public'),
                      subtitle: Text(
                        'Anyone can find and join it. Verified accounts only.',
                      ),
                    ),
                  ),
                ],
              ),
            ),
            if (_error != null) ...[
              const SizedBox(height: SolarisSpacing.s2),
              Text(
                _error!,
                style: theme.bodyMedium?.copyWith(color: palette.dangerText),
              ),
            ],
            const SizedBox(height: SolarisSpacing.s4),
            Text(
              'Rooms hold up to 100 members, you included.',
              style: theme.bodySmall?.copyWith(color: palette.textSecondary),
            ),
          ],
        ),
      ),
    );
  }
}
