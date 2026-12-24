@Tags(['visual'])
library;

import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:solaris/api/generated/matches/models/relation.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/theme/solaris_theme.dart';

import 'visual_harness.dart';

/// A page of the design system: a heading and its specimens.
class _Section extends StatelessWidget {
  const _Section(this.title, this.children);

  final String title;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: SolarisSpacing.s6),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          title.toUpperCase(),
          style: context.type.monoS.copyWith(
            color: context.colors.textTertiary,
          ),
        ),
        const SizedBox(height: SolarisSpacing.s3),
        for (final child in children) ...[
          child,
          const SizedBox(height: SolarisSpacing.s3),
        ],
      ],
    ),
  );
}

/// Links need a router; the specimens sit on one page.
Widget _page(List<Widget> sections, {PreferredSizeWidget? appBar}) {
  final router = GoRouter(
    routes: [
      GoRoute(
        path: '/',
        builder: (context, state) => Scaffold(
          appBar: appBar,
          body: SingleChildScrollView(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: sections,
            ),
          ),
        ),
      ),
    ],
  );
  return Router.withConfig(config: router);
}

DateTime _in(Duration wait) => DateTime.now().add(wait);

List<Widget> _buttons() => [
  _Section('C-BUTTON', [
    Button.primary(
      label: 'Send request',
      icon: Symbols.person_add_rounded,
      onPressed: () {},
    ),
    Button.secondary(
      label: 'Message',
      icon: Symbols.chat_rounded,
      onPressed: () {},
    ),
    Row(
      children: [
        Button.ghost(label: 'See all', onPressed: () {}),
        const SizedBox(width: 8),
        Button.destructive(
          label: 'Block',
          icon: Symbols.block_rounded,
          onPressed: () {},
        ),
      ],
    ),
    Button(
      label: 'Block',
      variant: ButtonVariant.destructiveConfirm,
      expand: true,
      onPressed: () {},
    ),
    const Button.primary(
      label: 'Save',
      onPressed: null,
      disabledReason: 'Nothing changed yet.',
      expand: true,
    ),
    Button.primary(
      label: 'Save',
      loading: true,
      loadingLabel: 'Saving',
      expand: true,
      onPressed: () {},
    ),
    Button.primary(
      label: 'Send',
      expand: true,
      rateLimitedUntil: _in(const Duration(seconds: 42)),
      onPressed: () {},
    ),
  ]),
];

List<Widget> _fields() => [
  _Section('C-TEXT-FIELD', [
    const SolarisTextField(label: 'E-mail', hint: 'you@example.com'),
    const SolarisTextField(
      label: 'Password',
      kind: TextFieldKind.password,
      errorText: 'Use at least 10 characters.',
    ),
    const SolarisTextField(
      label: 'Search films',
      kind: TextFieldKind.search,
      hint: 'Films, people, users',
    ),
    const SolarisTextField(
      label: 'Add details (optional)',
      kind: TextFieldKind.multiline,
      maxLength: 500,
      alwaysShowCounter: true,
      minLines: 2,
      maxLines: 3,
    ),
  ]),
  _Section('C-CHIP · C-SEGMENTED', [
    Wrap(
      spacing: 8,
      runSpacing: 8,
      children: [
        SolarisChip(label: 'Drama', selected: true, onTap: () {}),
        SolarisChip(label: 'Comedy', onTap: () {}),
        SolarisChip(label: 'Year', kind: ChipKind.dropdown, onTap: () {}),
        SolarisChip(label: '2023', kind: ChipKind.removable, onTap: () {}),
      ],
    ),
    Segmented<String>(
      value: 'matches',
      onChanged: (_) {},
      options: const [
        SegmentedOption(value: 'public', label: 'Public'),
        SegmentedOption(value: 'matches', label: 'Matches'),
        SegmentedOption(value: 'private', label: 'Only me'),
      ],
    ),
  ]),
  _Section('C-RATING-INPUT', [
    RatingInput(value: 3.5, onChanged: (_) {}),
    RatingInput(value: null, onChanged: (_) {}),
    const RatingStars(value: 4.5),
  ]),
];

List<Widget> _films() => [
  _Section('C-POSTER-CARD · C-SHELF', [
    const Wrap(
      crossAxisAlignment: WrapCrossAlignment.start,
      runSpacing: 8,
      children: [
        PosterCard(filmId: 1, title: 'Past Lives', size: PosterSize.s),
        SizedBox(width: 8),
        PosterCard(filmId: 2, title: 'Aftersun', watched: true, myRating: 4.5),
        SizedBox(width: 8),
        PosterCard(
          filmId: 3,
          title: 'Perfect Days',
          size: PosterSize.l,
          onWatchlist: true,
          overlayLabel: 'For you 4.6★',
        ),
      ],
    ),
    const Shelf(
      title: 'For you',
      trailingText: 'Not watched yet',
      children: [
        PosterCard(
          filmId: 4,
          title: 'Cure',
          caption: true,
          overlayLabel: 'For you 4.6★',
        ),
        PosterCard(
          filmId: 5,
          title: 'Close-Up',
          caption: true,
          overlayLabel: 'For you 4.5★',
        ),
        PosterCard(
          filmId: 6,
          title: 'Yi Yi',
          caption: true,
          overlayLabel: 'For you 4.5★',
        ),
      ],
    ),
    Shelf(
      title: 'Coming soon',
      subtitle: 'Turkish dates',
      onSeeAll: () {},
      children: const [
        PosterCard(
          filmId: 7,
          title: 'The Long Light',
          caption: true,
          dateTag: '20 Nov',
        ),
        PosterCard(
          filmId: 8,
          title: 'Kırık Ayna',
          caption: true,
          dateTag: '27 Nov',
          onWatchlist: true,
          captionDetail: 'From your watchlist',
        ),
      ],
    ),
    const Shelf(title: 'Loading', loading: true),
  ]),
];

List<Widget> _people() => [
  _Section('C-USER-CHIP · C-MATCH-BADGE · C-BLUE-TICK', [
    const UserChip(
      username: 'denizaydin',
      displayName: 'Deniz Aydın',
      matchPercent: 87,
    ),
    const UserChip(
      username: 'kadikoyfilm',
      displayName: 'Kadıköy Film Club',
      verified: true,
      subtitle: '@kadikoyfilm · 2.4k followers',
    ),
    const Row(
      children: [
        MatchBadge(percent: 94),
        SizedBox(width: 8),
        MatchBadge(percent: 41),
        SizedBox(width: 16),
        MatchBadge(percent: 87, kind: MatchBadgeKind.ring),
        SizedBox(width: 16),
        BlueTick(size: 20),
      ],
    ),
  ]),
  _Section('C-RELATION-BUTTON', [
    RelationButton(relation: Relation.none, name: 'deniz', onSend: () {}),
    RelationButton(
      relation: Relation.requestSent,
      name: 'deniz',
      onWithdraw: () {},
    ),
    RelationButton(
      relation: Relation.requestReceived,
      name: 'deniz',
      onAccept: () {},
      onDecline: () {},
    ),
    RelationButton(
      relation: Relation.matched,
      name: 'deniz',
      onMessage: () {},
      error: "This person isn't available.",
    ),
  ]),
  _Section('C-REVIEW-CARD', [
    const ReviewCard(
      username: 'mertkareler',
      displayName: 'Mert Kareler',
      rating: 4.5,
      text: 'Quiet, patient and devastating in the last ten minutes. The bar scene is one of the best of the decade.',
      time: '3 days ago',
      meta: '12 likes',
    ),
    const ReviewCard(
      username: 'ecewatches',
      displayName: 'Ece',
      verified: true,
      rating: 4,
      spoiler: true,
      filmTitle: 'Aftersun',
      text: 'The last scene is a memory of a memory.',
      time: '1 h',
    ),
  ]),
];

List<Widget> _chat() => [
  _Section('C-CHAT-BUBBLE · C-COMPOSER', [
    const ChatBubble(
      kind: BubbleKind.system,
      text: 'Deniz started a Movie Night vote',
    ),
    const ChatBubble(
      kind: BubbleKind.theirs,
      authorName: 'Selin Er',
      role: 'MOD',
      time: '20:12',
      text: 'Who is in for Friday? I can bring the projector.',
    ),
    const ChatBubble(
      kind: BubbleKind.mine,
      text: 'Count me in!',
      time: '20:14',
    ),
    const ChatBubble(
      kind: BubbleKind.theirs,
      authorName: 'Mert',
      spoilerFilm: 'Cure',
      text: 'The ending, though.',
    ),
    ChatBubble(
      kind: BubbleKind.mine,
      text: 'Sending this…',
      state: BubbleState.failed,
      onRetry: () {},
    ),
    const ChatBubble(kind: BubbleKind.deleted),
    Composer(onSend: (_) {}, onAdd: () {}, onSpoiler: () {}),
  ]),
];

List<Widget> _screenings() => [
  _Section('C-TICKET-CARD · C-COUNTDOWN', [
    const TicketCard(
      eyebrow: 'Tomorrow · Film Event',
      title: 'Kairo · 4K',
      venue: 'Kadıköy Sineması, Hall 1',
      weekday: 'Sun',
      day: '15',
      time: '21:00',
    ),
    Wrap(
      crossAxisAlignment: WrapCrossAlignment.center,
      runSpacing: 12,
      children: [
        Countdown(
          target: _in(const Duration(days: 5, hours: 8)),
          prefix: 'Closes in',
        ),
        const SizedBox(width: 16),
        Countdown(
          target: _in(const Duration(hours: 3)),
          kind: CountdownKind.large,
        ),
      ],
    ),
  ]),
  _Section('C-NIGHT-CARD · C-EVENT-CARD', [
    NightCard(
      nightId: 'n1',
      state: NightCardState.voting,
      title: 'Sunday double feature?',
      details: 'Slow Cinema Club · starts Sun 21:00',
      deadline: _in(const Duration(days: 2, hours: 3)),
      progress: '6 of 7 voted',
      people: const ['Deniz', 'Ece', 'Mert', 'Selin'],
      primaryAction: Button.primary(label: 'Vote', onPressed: () {}),
      secondaryAction: Button.secondary(label: 'Details', onPressed: () {}),
    ),
    NightCard(
      nightId: 'n2',
      state: NightCardState.live,
      title: 'Cure',
      details: 'Horror Thursdays · 1 h 12 min left',
      compact: true,
      primaryAction: Button.primary(label: 'Join chat', onPressed: () {}),
    ),
    EventCard(
      eventId: 'e1',
      state: EventCardState.going,
      title: 'Kairo · 4K',
      venue: 'Kadıköy Sineması',
      weekday: 'Sun',
      day: '15',
      time: '21:00',
      going: const ['Ece', 'Deniz'],
      goingText: '2 going · Ece, Deniz',
      primaryAction: Button.primary(
        label: 'Going',
        icon: Symbols.check_rounded,
        onPressed: () {},
      ),
    ),
  ]),
  _Section('C-SWIPE-CARD', [
    SizedBox(
      height: 560,
      child: SwipeCard(
        filmId: 1,
        title: 'Winter Sleep',
        meta: '2014 · 196 min · Nuri Bilge Ceylan',
        addedBy: 'Added by @ecewatches',
        onYes: () {},
        onNo: () {},
      ),
    ),
  ]),
];

List<Widget> _states() => [
  _Section('C-BANNER', const [
    SolarisBanner(
      kind: BannerKind.offline,
      text: "You're offline. Some things may not load.",
    ),
    SolarisBanner(kind: BannerKind.reconnecting, text: 'Reconnecting…'),
    SolarisBanner(kind: BannerKind.backOnline, text: 'Back online'),
    SolarisBanner(
      kind: BannerKind.info,
      text: 'Flag-only mode is on.',
      icon: Symbols.flag_rounded,
      action: 'Turn off',
    ),
  ]),
  _Section('C-EMPTY-STATE · C-ERROR-STATE · C-SKELETON', [
    EmptyState(
      title: 'No rooms yet',
      text: 'Join a public room or create your own.',
      actionLabel: 'Discover rooms',
      onAction: () {},
    ),
    ErrorState(inline: true, onRetry: () {}),
    const Skeleton.row(),
    const Row(
      children: [
        Skeleton.poster(),
        SizedBox(width: 8),
        Skeleton.poster(),
        SizedBox(width: 8),
        Expanded(child: Skeleton(height: 14)),
      ],
    ),
  ]),
  _Section('C-NOTIF-ROW', [
    NotifRow(
      leading: const NotifAvatar('Mert Kaya'),
      lead: 'Mert Kaya',
      rest: 'wants to be film twins · 87%',
      time: '5 min',
      unread: true,
      onTap: () {},
    ),
    NotifRow(
      leading: const NotifPoster(null),
      lead: 'New Movie Night',
      rest: 'in Slow Cinema Club · Fri 21:00',
      time: 'Today 18:02',
      unread: true,
      onTap: () {},
    ),
    NotifRow(
      leading: const NotifIcon(Symbols.gavel_rounded, danger: true),
      lead: 'Your review of Past Lives was removed.',
      rest: 'It broke the community rules.',
      time: 'Earlier',
      linkLabel: 'Read the community rules',
      onLink: () {},
      onTap: () {},
    ),
  ]),
];

void main() {
  final pages = <String, List<Widget> Function()>{
    'buttons': _buttons,
    'fields': _fields,
    'films': _films,
    'people': _people,
    'chat': _chat,
    'screenings': _screenings,
    'states': _states,
  };
  for (final MapEntry(key: page, value: build) in pages.entries) {
    for (final MapEntry(key: label, value: size) in phoneSizes.entries) {
      testWidgets('components: $page at $label', (tester) async {
        await shoot(
          tester,
          _page(build()),
          'components-$page-$label',
          size: Size(size.width, 1800),
        );
      });
    }
  }

  testWidgets('components: app bars', (tester) async {
    await shoot(
      tester,
      _page([
        _Section('C-APP-BAR', [
          const SolarisAppBar(brand: true, actions: [_BellDemo(unread: 3)]),
          const SolarisAppBar(
            title: 'Notifications',
            leading: AppBarLeading.back,
            trailing: _MarkAll(),
          ),
          const SolarisAppBar(
            title: 'Slow Cinema Club',
            subtitle: '24 members · Fri 21:00',
            leading: AppBarLeading.back,
            scrolled: true,
            actions: [
              AppBarAction(
                icon: Symbols.info_rounded,
                label: 'Room info',
                onPressed: null,
              ),
            ],
          ),
          SolarisAppBar(
            title: 'Change password',
            leading: AppBarLeading.close,
            trailing: TextButton(onPressed: () {}, child: const Text('Save')),
          ),
        ]),
        _Section('C-BOTTOM-NAV', [
          BottomNav(currentIndex: 0, onSelect: (_) {}, roomsUnread: 2),
          BottomNav(currentIndex: 2, onSelect: (_) {}),
        ]),
      ]),
      'components-bars-390',
      size: const Size(390, 900),
    );
  });

  testWidgets('components: sheets', (tester) async {
    await shoot(
      tester,
      Scaffold(
        body: Align(
          alignment: Alignment.bottomCenter,
          child: Material(
            color: SolarisColors.dark.surface3,
            borderRadius: const BorderRadius.vertical(
              top: Radius.circular(SolarisRadius.sheet),
            ),
            child: SolarisBottomSheet(
              title: 'Block @denizfilm?',
              text: "They can't contact you or see your cinema while signed in, and you won't see theirs. They won't be told.",
              actions: [
                Button(
                  label: 'Block',
                  icon: Symbols.block_rounded,
                  variant: ButtonVariant.destructive,
                  expand: true,
                  onPressed: () {},
                ),
                Button.secondary(
                  label: 'Cancel',
                  expand: true,
                  onPressed: () {},
                ),
              ],
            ),
          ),
        ),
      ),
      'components-sheet-390',
    );
  });

  testWidgets('C-CONFIRMATION: outlined verb, Cancel without a ring (RR-020)', (
    tester,
  ) async {
    await shoot(
      tester,
      const Scaffold(body: SizedBox.expand()),
      'confirmation-delete-entry-390',
      then: () async {
        unawaited(
          showConfirmation(
            tester.element(find.byType(Scaffold)),
            title: 'Delete this entry?',
            text: 'Up, watched 30 Jul 2026, and its review will be deleted. Your current rating for this film stays.',
            confirmLabel: 'Delete entry',
          ),
        );
      },
    );
  });
}

class _BellDemo extends StatelessWidget {
  const _BellDemo({required this.unread});

  final int unread;

  @override
  Widget build(BuildContext context) => Bell(unread: unread, onPressed: () {});
}

class _MarkAll extends StatelessWidget {
  const _MarkAll();

  @override
  Widget build(BuildContext context) =>
      TextButton(onPressed: () {}, child: const Text('Mark all as read'));
}
