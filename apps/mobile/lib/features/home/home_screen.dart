import 'package:flutter/material.dart';

import '../../app/app_shell.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import '../screenings/ticket_cards.dart';
import '../twins/twins_screen.dart';
import 'because_you_liked_shelf.dart';
import 'for_you_shelf.dart';

/// Home (M-HOME-01). For now the ticket cards of upcoming Film Events (FR-14.4, hidden without
/// tickets), then the For you and "People who liked X also liked" shelves (WBS-10.3); the other
/// sections of the design come with their features.
class HomeScreen extends StatelessWidget {
  const HomeScreen({super.key});

  @override
  Widget build(BuildContext context) => TestId(
    ScreenIds.home,
    child: Scaffold(
      appBar: AppBar(
        title: Semantics(
          label: 'Solaris',
          excludeSemantics: true,
          child: Text(
            'SOLARIS',
            style: Theme.of(context).textTheme.headlineMedium,
          ),
        ),
        actions: const [
          FilmTwinsButton(),
          BellButton(screenId: ScreenIds.home),
        ],
      ),
      body: ListView(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s4),
        children: const [
          TicketCards(),
          ForYouShelf(),
          SizedBox(height: SolarisSpacing.s6),
          BecauseYouLikedShelf(),
        ],
      ),
    ),
  );
}
