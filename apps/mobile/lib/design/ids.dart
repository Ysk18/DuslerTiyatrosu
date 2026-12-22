import 'package:flutter/widgets.dart';

import '../core/test_id.dart';

/// [child] with the test id [id], or [child] as it is when there is none. Every design
/// component takes an optional `id` this way (`apps/mobile/CLAUDE.md`, "Test ids").
Widget withTestId(String? id, Widget child) =>
    id == null ? child : TestId(id, child: child);
