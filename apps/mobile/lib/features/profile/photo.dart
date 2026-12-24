import 'dart:async';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:image_picker/image_picker.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/session/session_controller.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';

const _id = ScreenIds.profilePhoto;

/// Largest file accepted, as on the server (FR-07.4, SEC-PROF-06).
const photoMaxBytes = 5 * 1024 * 1024;

/// The side of the square photo the crop makes (NFR-16: the phone scales it before the upload;
/// the server checks type, size and dimensions again and strips metadata).
const photoSide = 512;

enum PhotoSource { library, camera }

typedef PhotoPicker = Future<Uint8List?> Function(PhotoSource source);
typedef PhotoCropper = Future<Uint8List?> Function(
  BuildContext context,
  Uint8List bytes,
);

/// Picks a photo with the platform's picker; `null` when the user cancels. The picker already
/// scales a camera photo down; the crop makes the final square.
Future<Uint8List?> pickWithImagePicker(PhotoSource source) async {
  final file = await ImagePicker().pickImage(
    source: source == PhotoSource.camera
        ? ImageSource.camera
        : ImageSource.gallery,
    maxWidth: 2048,
    maxHeight: 2048,
    imageQuality: 90,
    requestFullMetadata: false,
  );
  return file?.readAsBytes();
}

/// The picker the photo flow uses; tests replace it.
PhotoPicker pickPhoto = pickWithImagePicker;

/// The crop step; tests replace it.
PhotoCropper cropPhoto = openCropScreen;

/// Whether the camera explainer was shown in this run of the app.
bool _cameraExplained = false;

@visibleForTesting
void resetPhotoFlow() {
  _cameraExplained = false;
  photoUploads.clear();
}

bool _startsWith(Uint8List bytes, List<int> prefix, [int offset = 0]) {
  if (bytes.length < offset + prefix.length) return false;
  for (var n = 0; n < prefix.length; n++) {
    if (bytes[offset + n] != prefix[n]) return false;
  }
  return true;
}

/// Why a picked file can't be a profile photo.
sealed class PhotoProblem {
  const PhotoProblem();
}

final class TooLarge extends PhotoProblem {
  const TooLarge(this.bytes);

  final int bytes;

  String get megabytes => (bytes / (1024 * 1024)).toStringAsFixed(1);
}

final class Unsupported extends PhotoProblem {
  const Unsupported(this.format);

  /// "HEIC", "GIF"…, or `null` when the bytes say nothing known.
  final String? format;
}

/// What is wrong with [bytes] as a profile photo, or `null`. The type is read from the bytes,
/// as on the server; this only spares a useless upload.
PhotoProblem? photoProblem(Uint8List bytes) {
  final jpeg = _startsWith(bytes, const [0xFF, 0xD8, 0xFF]);
  final png = _startsWith(bytes, const [0x89, 0x50, 0x4E, 0x47]);
  final webp =
      _startsWith(bytes, 'RIFF'.codeUnits) &&
      _startsWith(bytes, 'WEBP'.codeUnits, 8);
  if (!jpeg && !png && !webp) {
    String? format;
    if (_startsWith(bytes, 'GIF8'.codeUnits)) format = 'GIF';
    if (_startsWith(bytes, 'ftypheic'.codeUnits, 4) ||
        _startsWith(bytes, 'ftypheix'.codeUnits, 4) ||
        _startsWith(bytes, 'ftypmif1'.codeUnits, 4)) {
      format = 'HEIC';
    }
    return Unsupported(format);
  }
  if (bytes.length > photoMaxBytes) return TooLarge(bytes.length);
  return null;
}

/// The photo on its way up, kept app-wide: leaving the cinema does not cancel it
/// (M-PROFILE-02.left-mid-upload), and a failed one is kept for Try again
/// (M-PROFILE-03.upload-failed). A photo the server refuses (`422`: a wrong type, a file it
/// cannot read, an animated image; BG-PROF-07, UI-172) is not kept: its reason waits in
/// [takeRefusal], since sending the same bytes again cannot help. The photo belongs to the session
/// it was chosen in: when that ends it is forgotten, so the next account on this phone never sees
/// or sends it (MCA-015).
class PhotoUploads extends ChangeNotifier {
  Uint8List? _bytes;
  bool _failed = false;
  bool _done = false;
  String? _refusal;
  SessionController? _session;
  int? _epoch;

  /// Counts the uploads and the clears: an answer to an earlier one changes nothing.
  int _run = 0;

  /// The cropped photo being sent or kept after a failure.
  Uint8List? get bytes => _bytes;
  bool get uploading => _bytes != null && !_failed && !_done;
  bool get failed => _failed;

  Future<bool> upload(
    SolarisApi api,
    SessionController session,
    Uint8List bytes,
  ) async {
    final run = ++_run;
    _session?.removeListener(_sessionChanged);
    _session = session..addListener(_sessionChanged);
    _epoch = session.epoch;
    _bytes = bytes;
    _failed = false;
    _done = false;
    notifyListeners();
    try {
      await api.profile.setPhoto(body: bytes);
      if (run != _run) return false;
      _done = true;
      notifyListeners();
      _bytes = null;
      return true;
    } on DioException catch (error) {
      if (run != _run) return false;
      final failure = ApiError.from(error);
      if (failure.status == 422) {
        _bytes = null;
        _refusal = failure.message;
      } else {
        _failed = true;
      }
      notifyListeners();
      return false;
    }
  }

  void _sessionChanged() {
    if (_session?.epoch != _epoch) clear();
  }

  /// The server's reason for refusing the last photo, once; `null` when there is none.
  String? takeRefusal() {
    final refusal = _refusal;
    _refusal = null;
    return refusal;
  }

  void clear() {
    _run++;
    _session?.removeListener(_sessionChanged);
    _session = null;
    _bytes = null;
    _failed = false;
    _done = false;
    _refusal = null;
    notifyListeners();
  }
}

final photoUploads = PhotoUploads();

enum _Choice { library, camera, remove }

class _SourceRow extends StatelessWidget {
  const _SourceRow({
    required this.id,
    required this.icon,
    required this.label,
    required this.onTap,
    this.danger = false,
  });

  final String id;
  final IconData icon;
  final String label;
  final VoidCallback? onTap;
  final bool danger;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final color = onTap == null
        ? colors.outlineStrong
        : danger
        ? colors.dangerText
        : colors.textPrimary;
    return TestId(
      id,
      child: Semantics(
        button: true,
        enabled: onTap != null,
        label: label,
        excludeSemantics: true,
        onTap: onTap,
        child: InkWell(
          onTap: onTap,
          borderRadius: BorderRadius.circular(SolarisRadius.m),
          child: ConstrainedBox(
            constraints: const BoxConstraints(minHeight: 52),
            child: Row(
              children: [
                Icon(icon, size: 22, color: color),
                const SizedBox(width: SolarisSpacing.s4 - 2),
                Text(
                  label,
                  style: context.type.bodyL.copyWith(
                    fontSize: 15,
                    color: color,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// The rows of the photo source (M-PROFILE-03.photo-source): gallery, camera, remove (disabled
/// while the default image shows).
class _SourceRows extends StatelessWidget {
  const _SourceRows({required this.hasPhoto, required this.onChoice});

  final bool hasPhoto;
  final ValueChanged<_Choice> onChoice;

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    mainAxisSize: MainAxisSize.min,
    children: [
      _SourceRow(
        id: '$_id.library',
        icon: Symbols.photo_library_rounded,
        label: 'Choose from gallery',
        onTap: () => onChoice(_Choice.library),
      ),
      _SourceRow(
        id: '$_id.camera',
        icon: Symbols.photo_camera_rounded,
        label: 'Take a photo',
        onTap: () => onChoice(_Choice.camera),
      ),
      _SourceRow(
        id: '$_id.remove',
        icon: Symbols.delete_rounded,
        label: 'Remove photo',
        danger: true,
        onTap: hasPhoto ? () => onChoice(_Choice.remove) : null,
      ),
    ],
  );
}

/// The photo flow of the owner's cinema (M-PROFILE-03, FR-07.4): source, the camera
/// explainer, the checks, the crop, then the upload in the background. [reload] reads the lobby
/// again after a change. [currentPhoto] gives the photo for Undo after Remove.
Future<void> changePhoto(
  BuildContext context, {
  required bool hasPhoto,
  required Future<void> Function() reload,
  Future<Uint8List?> Function()? currentPhoto,
}) async {
  // A photo that did not go up is offered first.
  if (photoUploads.failed) return showUploadFailed(context, reload: reload);
  final choice = await showSolarisSheet<_Choice>(
    context: context,
    builder: (sheet) => SolarisBottomSheet(
      id: _id,
      title: 'Profile photo',
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _SourceRows(
            hasPhoto: hasPhoto,
            onChoice: (choice) => Navigator.of(sheet).pop(choice),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            'JPEG, PNG or WebP, up to 5 MB.',
            style: sheet.type.bodyM.copyWith(color: sheet.colors.textSecondary),
          ),
        ],
      ),
    ),
  );
  if (choice == null || !context.mounted) return;
  await runPhotoChoice(
    context,
    choice: choice,
    reload: reload,
    currentPhoto: currentPhoto,
  );
}

Future<void> runPhotoChoice(
  BuildContext context, {
  required Object choice,
  required Future<void> Function() reload,
  Future<Uint8List?> Function()? currentPhoto,
}) async {
  final scope = AppScope.of(context);
  final api = scope.api;
  final session = scope.session;
  final epoch = session.epoch;
  if (choice == _Choice.remove) {
    final before = await currentPhoto?.call();
    try {
      await api.profile.removePhoto();
    } on DioException catch (error) {
      if (context.mounted) {
        showToast(context, ApiError.from(error).message, kind: ToastKind.error);
      }
      return;
    }
    await reload();
    if (!context.mounted) return;
    showToast(
      context,
      'Photo removed',
      id: '$_id.removed',
      actionLabel: before == null ? null : 'Undo',
      onAction: before == null
          ? null
          : () {
              // The toast outlives a log out: the photo is not the next account's.
              if (session.epoch != epoch) return;
              unawaited(_send(api, session, before, reload));
            },
    );
    return;
  }
  final source = choice == _Choice.camera
      ? PhotoSource.camera
      : PhotoSource.library;
  if (source == PhotoSource.camera && !_cameraExplained) {
    final go = await showConfirmation(
      context,
      id: '$_id.camera-permission',
      title: 'Use your camera?',
      text:
          'Solaris uses the camera only to take your profile photo. Next, your '
          'phone will ask for permission.',
      confirmLabel: 'Continue',
      cancelLabel: 'Not now',
      destructive: false,
      confirmElement: 'continue',
      cancelElement: 'not-now',
    );
    if (!go || !context.mounted) return;
    _cameraExplained = true;
  }
  while (context.mounted) {
    Uint8List? picked;
    try {
      picked = await pickPhoto(source);
    } on PlatformException {
      if (context.mounted) {
        showToast(context, "Couldn't open your photos.", kind: ToastKind.error);
      }
      return;
    }
    if (picked == null || !context.mounted) return;
    final problem = photoProblem(picked);
    if (problem == null) {
      final cropped = await cropPhoto(context, picked);
      if (cropped == null || !context.mounted) return;
      await _send(api, session, cropped, reload);
      return;
    }
    final again = await showConfirmation(
      context,
      id: switch (problem) {
        TooLarge() => '$_id.too-large',
        Unsupported() => '$_id.unsupported-format',
      },
      title: switch (problem) {
        TooLarge() => 'That photo is too big',
        Unsupported() => "We can't use this file",
      },
      text: switch (problem) {
        TooLarge(:final megabytes) =>
          'Photos can be up to 5 MB. This one is $megabytes MB. Pick a smaller '
              'one or take a new photo.',
        Unsupported(format: final String format) =>
          '$format files are not supported yet. Use a JPEG, PNG or WebP photo.',
        Unsupported() => 'Use a JPEG, PNG or WebP image.',
      },
      confirmLabel: 'Choose another',
      destructive: false,
      confirmElement: 'choose-another',
    );
    if (!again) return;
  }
}

/// Sends [bytes] in the background; a failure keeps them for Try again (the sheet below).
Future<void> _send(
  SolarisApi api,
  SessionController session,
  Uint8List bytes,
  Future<void> Function() reload,
) async {
  final saved = await photoUploads.upload(api, session, bytes);
  if (saved) await reload();
}

/// The server refused the photo (BG-PROF-07, UI-172): "We can't use this file" with its
/// [reason] (a wrong type, a file it cannot read, an animated image), and Choose another opens
/// the gallery again (M-PROFILE-03.unsupported-format).
Future<void> showPhotoRefused(
  BuildContext context,
  String reason, {
  required Future<void> Function() reload,
}) async {
  final again = await showConfirmation(
    context,
    id: '$_id.refused',
    title: "We can't use this file",
    text: reason,
    confirmLabel: 'Choose another',
    destructive: false,
    confirmElement: 'choose-another',
  );
  if (!again || !context.mounted) return;
  await runPhotoChoice(context, choice: _Choice.library, reload: reload);
}

/// "Upload didn't finish" (M-PROFILE-03.upload-failed): the kept crop, Try again or Cancel.
Future<void> showUploadFailed(
  BuildContext context, {
  required Future<void> Function() reload,
}) async {
  final bytes = photoUploads.bytes;
  if (bytes == null) return;
  final scope = AppScope.of(context);
  final retry = await showSolarisSheet<bool>(
    context: context,
    builder: (sheet) => SolarisBottomSheet(
      id: '$_id.upload-failed',
      title: "Upload didn't finish",
      text: 'Your cropped photo is kept. Check your connection and try again.',
      content: Center(
        child: ClipOval(
          child: Image.memory(
            bytes,
            width: 96,
            height: 96,
            fit: BoxFit.cover,
            errorBuilder: (_, _, _) => const SizedBox.square(dimension: 96),
          ),
        ),
      ),
      actions: [
        Button.primary(
          id: '$_id.upload-failed.retry',
          label: 'Try again',
          icon: Symbols.refresh_rounded,
          expand: true,
          onPressed: () => Navigator.of(sheet).pop(true),
        ),
        Button.secondary(
          id: '$_id.upload-failed.cancel',
          label: 'Cancel',
          expand: true,
          onPressed: () => Navigator.of(sheet).pop(false),
        ),
      ],
    ),
  );
  if (retry == true) {
    await _send(scope.api, scope.session, bytes, reload);
  } else if (retry == false) {
    photoUploads.clear();
  }
}

/// M-PROFILE-03 as its own page (`/profile/photo`): the same choices as the sheet.
class PhotoScreen extends StatelessWidget {
  const PhotoScreen({super.key});

  @override
  Widget build(BuildContext context) => SolarisScaffold(
    id: _id,
    appBar: const SolarisAppBar(
      id: _id,
      title: 'Profile photo',
      leading: AppBarLeading.close,
    ),
    body: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        _SourceRows(
          // Whether there is a photo to remove is the cinema's to know; here Remove is offered
          // and removing none is harmless.
          hasPhoto: true,
          onChoice: (choice) async {
            final navigator = Navigator.of(context);
            await runPhotoChoice(context, choice: choice, reload: () async {});
            if (navigator.canPop()) navigator.pop();
          },
        ),
        const SizedBox(height: SolarisSpacing.s2),
        Text(
          'JPEG, PNG or WebP, up to 5 MB.',
          style: context.type.bodyM.copyWith(
            color: context.colors.textSecondary,
          ),
        ),
      ],
    ),
  );
}

// ── Crop (M-PROFILE-03.crop) ──

/// Opens the crop screen for [bytes]; the square photo as PNG, or `null` on Cancel.
Future<Uint8List?> openCropScreen(BuildContext context, Uint8List bytes) =>
    Navigator.of(context, rootNavigator: true).push<Uint8List>(
      MaterialPageRoute(
        fullscreenDialog: true,
        builder: (_) => PhotoCropScreen(bytes: bytes),
      ),
    );

/// Circle mask over the chosen photo: pinch and drag, or the zoom slider and the rotate
/// button; "Use photo" makes a [photoSide] square.
class PhotoCropScreen extends StatefulWidget {
  const PhotoCropScreen({super.key, required this.bytes});

  final Uint8List bytes;

  @override
  State<PhotoCropScreen> createState() => _PhotoCropScreenState();
}

class _PhotoCropScreenState extends State<PhotoCropScreen> {
  final _transform = TransformationController();
  ui.Image? _image;
  bool _failed = false;
  bool _busy = false;
  double _zoom = 1;
  double _side = 0;

  @override
  void initState() {
    super.initState();
    _transform.addListener(_transformed);
    unawaited(_decode(widget.bytes));
  }

  @override
  void dispose() {
    _transform.dispose();
    _image?.dispose();
    super.dispose();
  }

  void _transformed() {
    final scale = _transform.value.getMaxScaleOnAxis();
    if ((scale - _zoom).abs() > 0.001) setState(() => _zoom = scale);
  }

  Future<void> _decode(Uint8List bytes) async {
    try {
      final codec = await ui.instantiateImageCodec(bytes);
      final frame = await codec.getNextFrame();
      if (!mounted) return;
      setState(() => _image = frame.image);
    } on Object {
      if (mounted) setState(() => _failed = true);
    }
  }

  /// The image drawn at the size that covers the crop square.
  Size _cover(ui.Image image, double side) {
    final scale = side / math.min(image.width, image.height);
    return Size(image.width * scale, image.height * scale);
  }

  void _setZoom(double zoom) {
    final side = _side;
    final center = Offset(side / 2, side / 2);
    final current = _transform.value;
    final focal = MatrixUtils.transformPoint(Matrix4.inverted(current), center);
    final scale = zoom;
    _transform.value = Matrix4.identity()
      ..translateByDouble(
        center.dx - focal.dx * scale,
        center.dy - focal.dy * scale,
        0,
        1,
      )
      ..scaleByDouble(scale, scale, 1, 1);
  }

  Future<void> _rotate() async {
    final image = _image;
    if (image == null) return;
    final recorder = ui.PictureRecorder();
    Canvas(recorder)
      ..translate(image.height.toDouble(), 0)
      ..rotate(math.pi / 2)
      ..drawImage(image, Offset.zero, Paint());
    final rotated = await recorder.endRecording().toImage(
      image.height,
      image.width,
    );
    if (!mounted) return;
    setState(() {
      _image = rotated;
      _transform.value = Matrix4.identity();
    });
    image.dispose();
  }

  Future<void> _use() async {
    final image = _image;
    if (image == null || _side == 0) return;
    setState(() => _busy = true);
    final cover = _cover(image, _side);
    final inverse = Matrix4.inverted(_transform.value);
    final topLeft = MatrixUtils.transformPoint(inverse, Offset.zero);
    final bottomRight = MatrixUtils.transformPoint(
      inverse,
      Offset(_side, _side),
    );
    final toImage = image.width / cover.width;
    final source = Rect.fromPoints(topLeft * toImage, bottomRight * toImage);
    final recorder = ui.PictureRecorder();
    Canvas(recorder).drawImageRect(
      image,
      source,
      Rect.fromLTWH(0, 0, photoSide.toDouble(), photoSide.toDouble()),
      Paint()..filterQuality = FilterQuality.high,
    );
    final square = await recorder.endRecording().toImage(photoSide, photoSide);
    final data = await square.toByteData(format: ui.ImageByteFormat.png);
    square.dispose();
    if (!mounted) return;
    Navigator.of(context).pop(data?.buffer.asUint8List());
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final image = _image;
    return TestId(
      '$_id.crop',
      child: Scaffold(
        backgroundColor: colors.surface0,
        body: SafeArea(
          child: Column(
            children: [
              SizedBox(
                height: 40,
                child: Center(
                  child: Text(
                    'Pinch to zoom, drag to move',
                    style: type.bodyM.copyWith(color: colors.textPrimary),
                  ),
                ),
              ),
              Expanded(
                child: LayoutBuilder(
                  builder: (context, constraints) {
                    final side = math.min(
                      constraints.maxWidth - SolarisSpacing.s8 * 2,
                      constraints.maxHeight - SolarisSpacing.s8,
                    );
                    _side = side;
                    if (_failed) {
                      return Center(
                        child: Text(
                          "Couldn't read this photo. Choose another one.",
                          style: type.bodyM.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                      );
                    }
                    if (image == null) {
                      return const Center(child: CircularProgressIndicator());
                    }
                    final cover = _cover(image, side);
                    return Center(
                      child: SizedBox.square(
                        dimension: side,
                        child: Stack(
                          clipBehavior: Clip.none,
                          children: [
                            InteractiveViewer(
                              transformationController: _transform,
                              minScale: 1,
                              maxScale: 4,
                              constrained: false,
                              clipBehavior: Clip.none,
                              child: SizedBox.fromSize(
                                size: cover,
                                child: RawImage(image: image, fit: BoxFit.fill),
                              ),
                            ),
                            IgnorePointer(
                              child: CustomPaint(
                                size: Size.square(side),
                                painter: _MaskPainter(
                                  scrim: colors.surface0.withValues(
                                    alpha: 0.62,
                                  ),
                                  ring: colors.textPrimary,
                                ),
                              ),
                            ),
                          ],
                        ),
                      ),
                    );
                  },
                ),
              ),
              Container(
                color: colors.surface0,
                padding: const EdgeInsets.fromLTRB(
                  SolarisSpacing.s5,
                  SolarisSpacing.s4,
                  SolarisSpacing.s5,
                  SolarisSpacing.s5,
                ),
                child: Column(
                  children: [
                    Row(
                      children: [
                        Icon(
                          Symbols.zoom_out_rounded,
                          size: 20,
                          color: colors.textSecondary,
                        ),
                        Expanded(
                          child: Semantics(
                            label: 'Zoom',
                            value: '${(_zoom * 100).round()}%',
                            child: Slider(
                              key: const ValueKey('$_id.crop.zoom'),
                              value: _zoom.clamp(1, 4),
                              min: 1,
                              max: 4,
                              activeColor: colors.accentText,
                              inactiveColor: colors.outlineSubtle,
                              thumbColor: colors.textPrimary,
                              onChanged: image == null ? null : _setZoom,
                            ),
                          ),
                        ),
                        Icon(
                          Symbols.zoom_in_rounded,
                          size: 20,
                          color: colors.textSecondary,
                        ),
                        const SizedBox(width: SolarisSpacing.s3),
                        AppBarAction(
                          id: '$_id.crop.rotate',
                          icon: Symbols.rotate_right_rounded,
                          label: 'Rotate',
                          onPressed: image == null ? null : _rotate,
                        ),
                      ],
                    ),
                    const SizedBox(height: SolarisSpacing.s3),
                    Row(
                      children: [
                        Expanded(
                          child: Button.secondary(
                            id: '$_id.crop.cancel',
                            label: 'Cancel',
                            expand: true,
                            onPressed: () => Navigator.of(context).pop(),
                          ),
                        ),
                        const SizedBox(width: SolarisSpacing.s2),
                        Expanded(
                          child: Button.primary(
                            id: '$_id.crop.use',
                            label: 'Use photo',
                            expand: true,
                            loading: _busy,
                            onPressed: image == null ? null : _use,
                          ),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _MaskPainter extends CustomPainter {
  const _MaskPainter({required this.scrim, required this.ring});

  final Color scrim;
  final Color ring;

  @override
  void paint(Canvas canvas, Size size) {
    final circle = Rect.fromLTWH(0, 0, size.width, size.height);
    final outside = Path()
      ..fillType = PathFillType.evenOdd
      ..addRect(circle.inflate(2000))
      ..addOval(circle);
    canvas
      ..drawPath(outside, Paint()..color = scrim)
      ..drawOval(
        circle,
        Paint()
          ..color = ring
          ..style = PaintingStyle.stroke
          ..strokeWidth = 2,
      );
  }

  @override
  bool shouldRepaint(_MaskPainter old) =>
      old.scrim != scrim || old.ring != ring;
}
