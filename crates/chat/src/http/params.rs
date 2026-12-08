//! Path and query parameters in the error contract (design D14), as `moderation`'s routes do:
//! a malformed id in the path is `404 not_found`, the same answer as an id that does not exist,
//! and a wrong query value is `422 validation` with a fixed message that never quotes it.

use axum::extract::{
    Path, Query,
    rejection::{PathRejection, QueryRejection},
};
use kernel::AppError;

pub(super) fn path<T>(path: Result<Path<T>, PathRejection>) -> Result<T, AppError> {
    path.map(|Path(value)| value)
        .map_err(|_| AppError::NotFound)
}

pub(super) fn query<T>(query: Result<Query<T>, QueryRejection>) -> Result<T, AppError> {
    query.map(|Query(value)| value).map_err(|_| {
        AppError::Validation(
            "A query parameter has a wrong value: `page` is a number from 0, `before` a message id."
                .into(),
        )
    })
}
