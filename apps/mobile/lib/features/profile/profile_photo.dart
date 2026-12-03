import 'dart:typed_data';

import 'package:flutter/material.dart';

import '../../app/app_scope.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// A round profile photo (FR-07.4). The photo follows the profile's privacy level, so it is
/// fetched with the session's token through the API client, at `?v=<photo_version>`, not as a
/// bare image URL. Without a photo, or when it can't be read, the username's first letter stands
/// in.
class ProfilePhoto extends StatefulWidget {
  const ProfilePhoto({
    super.key,
    required this.id,
    required this.username,
    required this.version,
    this.size = SolarisSize.avatarL,
  });

  /// The test id of the photo.
  final String id;
  final String username;

  /// `null`: the user has no photo.
  final String? version;
  final double size;

  @override
  State<ProfilePhoto> createState() => _ProfilePhotoState();
}

class _ProfilePhotoState extends State<ProfilePhoto> {
  Uint8List? _bytes;

  /// The version [_bytes] belong to, or the one being read.
  String? _loaded;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _fetch();
  }

  @override
  void didUpdateWidget(ProfilePhoto oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.version != widget.version ||
        oldWidget.username != widget.username) {
      _fetch();
    }
  }

  void _fetch() {
    final version = widget.version;
    if (version == null) {
      if (_bytes != null || _loaded != null) {
        setState(() {
          _bytes = null;
          _loaded = null;
        });
      }
      return;
    }
    if (version == _loaded) return;
    _loaded = version;
    AppScope.of(context).api.profile
        .photo(username: widget.username, v: version)
        .then((data) {
          if (mounted && _loaded == version) {
            setState(() => _bytes = Uint8List.fromList(data));
          }
        })
        .catchError((Object _) {
          // The letter stays: a missing file (`404`) looks like no photo.
          if (mounted && _loaded == version) setState(() => _bytes = null);
        });
  }

  @override
  Widget build(BuildContext context) {
    final bytes = _bytes;
    final letter = _Letter(username: widget.username, size: widget.size);
    return TestId(
      widget.id,
      child: Semantics(
        label: '${widget.username}’s photo',
        image: true,
        child: ClipOval(
          child: SizedBox.square(
            dimension: widget.size,
            child: bytes == null || widget.version == null
                ? letter
                : Image.memory(
                    bytes,
                    fit: BoxFit.cover,
                    gaplessPlayback: true,
                    errorBuilder: (context, error, stack) => letter,
                  ),
          ),
        ),
      ),
    );
  }
}

class _Letter extends StatelessWidget {
  const _Letter({required this.username, required this.size});

  final String username;
  final double size;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final first = username.isEmpty ? '?' : username.characters.first;
    return ColoredBox(
      color: palette.accentContainer,
      child: Center(
        child: ExcludeSemantics(
          child: Text(
            first.toUpperCase(),
            textScaler: TextScaler.noScaling,
            style: SolarisText.displayS.copyWith(color: palette.accentText),
          ),
        ),
      ),
    );
  }
}
