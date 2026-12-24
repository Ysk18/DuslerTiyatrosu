/**
 * The design system of the web app: one component per `C-…` ID of design/components.md, named
 * after it (C-POSTER-CARD → PosterCard), built only from the tokens (tokens.css, generated from
 * design/tokens/solaris.tokens.json). Screens import from here, never from a file inside.
 */
export { AppBar } from './AppBar.tsx';
export { Banner, type BannerKind, type BannerTone } from './Banner.tsx';
export { Bell } from './Bell.tsx';
export {
  ACCOUNT_TYPE_NAMES,
  bellLabel,
  countdownWords,
  initials,
  posterLabel,
  tickTooltip,
} from './labels.ts';
export { BlueTick } from './BlueTick.tsx';
export { BottomNav, type BottomNavItem } from './BottomNav.tsx';
export { BottomSheet } from './BottomSheet.tsx';
export {
  Button,
  ButtonLink,
  type ButtonProps,
  type ButtonSize,
  type ButtonVariant,
} from './Button.tsx';
export { buttonClasses } from './buttonStyles.ts';
export {
  type BubbleAuthor,
  type BubbleSpoiler,
  type BubbleState,
  ChatBubble,
  LinkedText,
} from './ChatBubble.tsx';
export { linkParts } from './linkParts.ts';
export { Chip, ReasonChip } from './Chip.tsx';
export { Composer } from './Composer.tsx';
export { Confirmation } from './Confirmation.tsx';
export { Countdown } from './Countdown.tsx';
export { cx } from './cx.ts';
export { DataTable, type Column, type Sort } from './DataTable.tsx';
export { Dialog, type DialogProps } from './Dialog.tsx';
export { EmptyState } from './EmptyState.tsx';
export { ErrorState } from './ErrorState.tsx';
export { EventCard, type EventState } from './EventCard.tsx';
export {
  formatWait,
  type Layout,
  useCountdown,
  useGoBack,
  useLayout,
  useMediaQuery,
  useReducedMotion,
  useRetryWhenOnline,
  useSecondsUntil,
} from './hooks.ts';
export { Icon } from './Icon.tsx';
export { tmdbImage, type TmdbSize } from './images.ts';
export { FilmLink, PersonLink, UserLink } from './links.tsx';
export { Logo, LogoMark } from './Logo.tsx';
export { MatchBadge } from './MatchBadge.tsx';
export { ContextMenu, Menu, type MenuEntry } from './Menu.tsx';
export { fadeInImage } from './motion.ts';
export { NightCard, type NightState } from './NightCard.tsx';
export { NotFound } from './NotFound.tsx';
export { NotifLead, NotifRow } from './NotifRow.tsx';
export { PosterCard, PosterSkeleton, type PosterFilm, type PosterSize } from './PosterCard.tsx';
export { RatingInput, RatingStars } from './RatingInput.tsx';
export { type Relation, RelationButton } from './RelationButton.tsx';
export { REPORT_COMMENT_LIMIT, ReportSheet } from './ReportSheet.tsx';
export { ReviewCard } from './ReviewCard.tsx';
export { SafetyMenu, type SafetyMenuEntry } from './SafetyMenu.tsx';
export { type SegmentedOption, Segmented } from './Segmented.tsx';
export { SensitiveVeil } from './SensitiveVeil.tsx';
export { Shelf, ShelfArrows } from './Shelf.tsx';
export { type ShelfScroller, shelfRow, useShelfScroll } from './shelfScroll.ts';
export { Skeleton } from './Skeleton.tsx';
export { SpoilerVeil } from './SpoilerVeil.tsx';
export { Spinner } from './Spinner.tsx';
export { StatusBadge, type StatusKind } from './StatusBadge.tsx';
export { Switch } from './Switch.tsx';
export { SystemPage } from './SystemPage.tsx';
export { type TabItem, Tabs } from './Tabs.tsx';
export { type FieldNote, TextField, type TextFieldProps } from './TextField.tsx';
export { DateTimeField } from './DateTimeField.tsx';
export { parseDateText, parseTimeText } from './dateText.ts';
export { TicketCard } from './TicketCard.tsx';
export { Toast, ToastProvider, type ToastTone } from './Toast.tsx';
export { type ShownToast, useToast, useToastLift } from './toastContext.ts';
export { Avatar, type ChipUser, UserAvatar, UserChip } from './UserChip.tsx';
export { Sidebar, SidebarLink, WebShell } from './WebShell.tsx';
