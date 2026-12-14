import 'package:flutter/material.dart';

import '../../app/app_shell.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import 'cinema_screen.dart';
import 'profile_parts.dart';

/// The Profile tab: the signed-in user's own cinema (M-PROFILE-02). It reads who is signed in,
/// then shows their cinema with the owner's view.
class MyCinemaScreen extends StatefulWidget {
  const MyCinemaScreen({super.key});

  @override
  State<MyCinemaScreen> createState() => _MyCinemaScreenState();
}

class _MyCinemaScreenState extends State<MyCinemaScreen> {
  Future<String?>? _me;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _me ??= signedInUsername(context);
  }

  @override
  Widget build(BuildContext context) {
    const id = ScreenIds.myCinema;
    final actions = [
      const SettingsButton(screenId: id),
      const BellButton(screenId: id),
    ];
    return FutureBuilder<String?>(
      future: _me,
      builder: (context, snapshot) {
        final username = snapshot.data;
        if (username != null) {
          return CinemaView(
            username: username,
            viewer: Future.value(username),
            actions: actions,
          );
        }
        return TestId(
          id,
          child: Scaffold(
            appBar: AppBar(title: const Text('My cinema'), actions: actions),
            body: snapshot.connectionState == ConnectionState.done
                ? FailedLoad(
                    id: '$id.try-again',
                    retry: () =>
                        setState(() => _me = signedInUsername(context)),
                  )
                : const LoadingLine(),
          ),
        );
      },
    );
  }
}
