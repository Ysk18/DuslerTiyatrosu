use axum::Router;

use crate::{ContentKind, ContentRef, ModerationService, NewReport, ReportReason};

/// OpenAPI description of the moderation routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
// `POST /api/reports` takes `NewReport`; the route lands with the moderation backend, once the
// `Actor` extractor is on `develop`. The types are listed now so clients can be generated.
#[openapi(components(schemas(NewReport, ContentRef, ContentKind, ReportReason)))]
pub struct ApiDoc;

/// Routes of the moderation area. `services/api` mounts them under `/api`.
pub fn router(service: ModerationService) -> Router {
    Router::<ModerationService>::new().with_state(service)
}
