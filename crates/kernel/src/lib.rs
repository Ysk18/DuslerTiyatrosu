//! Shared kernel: the small set of types every crate uses.
//!
//! Only add something here when at least two areas need it. Domain logic never lives here.

pub mod actor;
pub mod error;
pub mod events;
pub mod extract;
pub mod ids;

pub use actor::{Actor, ActorResolver, ActorResolverHandle, Role};
pub use error::AppError;
pub use events::{DomainEvent, EventBus, VerificationDecision};
pub use extract::JsonBody;
pub use ids::{FilmEventId, FilmId, MessageId, MovieNightId, PersonId, RoomId, SessionId, UserId};
