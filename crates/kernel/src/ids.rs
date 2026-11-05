//! Typed identifiers, so a `UserId` can never be passed where a `RoomId` is expected.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! id {
    ($(#[$meta:meta])* $name:ident($inner:ty)) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, sqlx::Type)]
        #[serde(transparent)]
        #[sqlx(transparent)]
        pub struct $name(pub $inner);

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

id!(UserId(Uuid));
id!(
    /// TMDB movie id: films are imported from TMDB and keep its id.
    FilmId(i64)
);
id!(
    /// TMDB person id.
    PersonId(i64)
);
id!(RoomId(Uuid));
id!(MessageId(Uuid));
id!(MovieNightId(Uuid));
id!(FilmEventId(Uuid));
