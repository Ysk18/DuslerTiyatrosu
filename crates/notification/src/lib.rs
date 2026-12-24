//! In-app notifications for every social and reminder event, delivered live over the realtime hub.
//!
//! Plan tasks: T-12. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod photos;
mod release;
mod service;
mod store;
mod subjects;

pub use domain::{
    NotificationDeletedFrame, NotificationFrame, NotificationKind, NotificationPage,
    NotificationReadFrame, NotificationTextPart, NotificationUser, NotificationView, UnreadCount,
};
pub use http::{ApiDoc, router};
pub use photos::NotificationPhotos;
pub use release::{ReleaseWatchers, ReleasedFilm};
pub use service::NotificationService;
pub use subjects::{NoticeSubjects, Subject, SubjectFilm, SubjectOf};
