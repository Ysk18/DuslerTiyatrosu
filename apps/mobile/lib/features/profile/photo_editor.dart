import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:image_picker/image_picker.dart';

import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'profile_parts.dart';
import 'profile_photo.dart';

/// Largest file accepted, as on the server (FR-07.4, SEC-PROF-06).
const photoMaxBytes = 5 * 1024 * 1024;

/// The longest side the picker hands over: the device scales and re-encodes the image before
/// the upload (NFR-16), which also leaves the original's metadata behind. The server checks
/// everything again (type by bytes, 5 MB, 4096 px, no animation) and strips what is left.
const photoPickSize = 1024.0;

enum PhotoSource { library, camera }

typedef PhotoPicker = Future<Uint8List?> Function(PhotoSource source);

/// Picks a photo with the platform's picker; `null` when the user cancels.
Future<Uint8List?> pickWithImagePicker(PhotoSource source) async {
  final file = await ImagePicker().pickImage(
    source: source == PhotoSource.camera
        ? ImageSource.camera
        : ImageSource.gallery,
    maxWidth: photoPickSize,
    maxHeight: photoPickSize,
    imageQuality: 85,
    requestFullMetadata: false,
  );
  return file?.readAsBytes();
}

/// The picker the editor uses; tests replace it.
PhotoPicker pickPhoto = pickWithImagePicker;

bool _startsWith(Uint8List bytes, List<int> prefix, [int offset = 0]) {
  if (bytes.length < offset + prefix.length) return false;
  for (var n = 0; n < prefix.length; n++) {
    if (bytes[offset + n] != prefix[n]) return false;
  }
  return true;
}

/// Why [bytes] cannot be a profile photo, in the design's words (`copy.md`), or `null` when it
/// can. The type is read from the bytes, as on the server; this only spares a useless upload.
@visibleForTesting
String? photoProblem(Uint8List bytes) {
  final jpeg = _startsWith(bytes, const [0xFF, 0xD8, 0xFF]);
  final png = _startsWith(bytes, const [0x89, 0x50, 0x4E, 0x47]);
  final webp =
      _startsWith(bytes, 'RIFF'.codeUnits) &&
      _startsWith(bytes, 'WEBP'.codeUnits, 8);
  if (!jpeg && !png && !webp) return 'Use a JPEG, PNG or WebP image.';
  if (bytes.length > photoMaxBytes) {
    return 'This photo is over 5 MB. Choose a smaller one.';
  }
  return null;
}

enum _Choice { library, camera, remove }

/// The owner's lobby header (M-PROFILE-02, M-PROFILE-03; FR-07.4): the photo is a button that
/// opens the photo sheet (library, camera, remove). A picked photo is checked, then uploaded
/// while the lobby stays usable ("Cancel upload"); a failed upload keeps the photo for Try
/// again, and the old photo stays until the new one is saved.
class PhotoEditor extends StatefulWidget {
  const PhotoEditor({
    super.key,
    required this.id,
    required this.username,
    required this.version,
    required this.title,
    required this.onChanged,
  });

  /// The screen's test id.
  final String id;
  final String username;
  final String? version;

  /// What stands next to the photo (the cinema's name).
  final Widget title;

  /// After a new or removed photo: reads the lobby again.
  final Future<void> Function() onChanged;

  @override
  State<PhotoEditor> createState() => _PhotoEditorState();
}

class _PhotoEditorState extends State<PhotoEditor> {
  CancelToken? _upload;

  /// The photo whose upload failed for a reason worth trying again.
  Uint8List? _failed;
  var _removing = false;

  Future<void> _open() async {
    final hasPhoto = widget.version != null;
    final choice = await showModalBottomSheet<_Choice>(
      context: context,
      useRootNavigator: true,
      showDragHandle: true,
      builder: (context) => _PhotoSheet(hasPhoto: hasPhoto),
    );
    if (choice == null || !mounted) return;
    if (choice == _Choice.remove) return _remove();
    Uint8List? bytes;
    try {
      bytes = await pickPhoto(
        choice == _Choice.camera ? PhotoSource.camera : PhotoSource.library,
      );
    } on PlatformException {
      if (mounted) showToast(context, "Couldn't open your photos.");
      return;
    }
    if (bytes == null || !mounted) return;
    final problem = photoProblem(bytes);
    if (problem != null) {
      showToast(context, problem);
      return;
    }
    await _send(bytes);
  }

  Future<void> _send(Uint8List bytes) async {
    final token = CancelToken();
    setState(() {
      _upload = token;
      _failed = null;
    });
    try {
      await AppScope.of(context).api.profile
          .setPhoto(body: bytes, cancelToken: token);
      if (!mounted) return;
      setState(() => _upload = null);
      showToast(context, 'Your lobby is saved');
      await widget.onChanged();
    } catch (error) {
      if (!mounted) return;
      final dio = error is DioException ? error : null;
      final cancelled = dio != null && CancelToken.isCancel(dio);
      final status = dio?.response?.statusCode;
      setState(() {
        _upload = null;
        // Retrying helps after a lost connection or a server failure, not after a refusal.
        if (!cancelled && (status == null || status >= 500)) _failed = bytes;
      });
      if (status != null && status < 500) {
        showToast(
          context,
          failureText(error, "Couldn't upload your photo. Try again."),
        );
      }
    }
  }

  Future<void> _remove() async {
    setState(() => _removing = true);
    try {
      await AppScope.of(context).api.profile.removePhoto();
      if (!mounted) return;
      showToast(context, 'Photo removed');
      await widget.onChanged();
    } catch (error) {
      if (mounted) {
        showToast(
          context,
          failureText(error, "Couldn't remove your photo. Try again."),
        );
      }
    } finally {
      if (mounted) setState(() => _removing = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final id = widget.id;
    final palette = context.palette;
    final uploading = _upload != null;
    final failed = _failed;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            TestId(
              '$id.change-photo',
              child: Semantics(
                button: true,
                label: 'Change your profile photo',
                child: InkWell(
                  customBorder: const CircleBorder(),
                  onTap: uploading || _removing ? null : _open,
                  child: Stack(
                    alignment: Alignment.center,
                    children: [
                      ProfilePhoto(
                        id: '$id.photo',
                        username: widget.username,
                        version: widget.version,
                      ),
                      if (uploading || _removing)
                        Container(
                          width: SolarisSize.avatarL,
                          height: SolarisSize.avatarL,
                          decoration: BoxDecoration(
                            shape: BoxShape.circle,
                            color: palette.scrimDefault,
                          ),
                          child: const Padding(
                            padding: EdgeInsets.all(SolarisSpacing.s6),
                            child: CircularProgressIndicator(),
                          ),
                        ),
                    ],
                  ),
                ),
              ),
            ),
            const SizedBox(width: SolarisSpacing.s4),
            Expanded(child: widget.title),
          ],
        ),
        if (uploading)
          Wrap(
            spacing: SolarisSpacing.s2,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Semantics(liveRegion: true, child: const Text('Uploading…')),
              TestId(
                '$id.cancel-upload',
                child: TextButton(
                  onPressed: () => _upload?.cancel(),
                  child: const Text('Cancel upload'),
                ),
              ),
            ],
          ),
        if (failed != null) ...[
          const ErrorLine(
            'Your photo is kept. Check your connection and try again.',
          ),
          TestId(
            '$id.photo-retry',
            child: OutlinedButton(
              onPressed: () => _send(failed),
              child: const Text('Try again'),
            ),
          ),
        ],
      ],
    );
  }
}

/// The photo sheet (M-PROFILE-03.photo-source).
class _PhotoSheet extends StatelessWidget {
  const _PhotoSheet({required this.hasPhoto});

  final bool hasPhoto;

  @override
  Widget build(BuildContext context) {
    const id = ScreenIds.profilePhoto;
    final palette = context.palette;
    return TestId(
      id,
      child: SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            TestId(
              '$id.library',
              child: ListTile(
                leading: const Icon(Icons.photo_library_outlined),
                title: const Text('Choose from library'),
                onTap: () => Navigator.of(context).pop(_Choice.library),
              ),
            ),
            TestId(
              '$id.camera',
              child: ListTile(
                leading: const Icon(Icons.photo_camera_outlined),
                title: const Text('Take a photo'),
                onTap: () => Navigator.of(context).pop(_Choice.camera),
              ),
            ),
            if (hasPhoto)
              TestId(
                '$id.remove',
                child: ListTile(
                  leading: Icon(
                    Icons.delete_outline,
                    color: palette.dangerText,
                  ),
                  title: Text(
                    'Remove photo',
                    style: TextStyle(color: palette.dangerText),
                  ),
                  onTap: () => Navigator.of(context).pop(_Choice.remove),
                ),
              ),
            Padding(
              padding: const EdgeInsets.all(SolarisSpacing.s4),
              child: Text(
                'JPEG, PNG or WebP, up to 5 MB.',
                style: TextStyle(color: palette.textSecondary),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
