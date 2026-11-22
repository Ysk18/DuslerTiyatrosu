use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::json;

/// The one error type of the API. Every handler returns `Result<_, AppError>`, so every client
/// sees the same JSON shape: `{"error": {"code": "not_found", "message": "..."}}`.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Also used when the caller may not know the resource exists (blocked user, private profile).
    #[error("not found")]
    NotFound,
    #[error("authentication required")]
    Unauthorized,
    #[error("forbidden")]
    Forbidden,
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Conflict(String),
    /// Correct password, but the e-mail address is not verified yet. 403 "email_not_verified".
    #[error("e-mail address not verified")]
    EmailNotVerified,
    /// The account is suspended. 403 "account_suspended".
    #[error("account suspended")]
    AccountSuspended,
    /// 429 "rate_limited" with a `Retry-After: <secs>` header (whole seconds).
    #[error("too many requests")]
    RateLimited { retry_after_secs: u64 },
    /// Details are logged, never sent to the client.
    #[error(transparent)]
    Internal(Box<dyn std::error::Error + Send + Sync>),
}

impl AppError {
    pub fn internal(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Self {
        Self::Internal(error.into())
    }

    fn status_and_code(&self) -> (StatusCode, &'static str) {
        match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            Self::Forbidden => (StatusCode::FORBIDDEN, "forbidden"),
            Self::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "validation"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            Self::EmailNotVerified => (StatusCode::FORBIDDEN, "email_not_verified"),
            Self::AccountSuspended => (StatusCode::FORBIDDEN, "account_suspended"),
            Self::RateLimited { .. } => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        match error {
            sqlx::Error::RowNotFound => Self::NotFound,
            other => Self::internal(other),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = self.status_and_code();
        let message = match &self {
            Self::Internal(error) => {
                tracing::error!(%error, "internal error");
                "internal server error".to_owned()
            }
            other => other.to_string(),
        };

        let mut response = (
            status,
            Json(json!({ "error": { "code": code, "message": message } })),
        )
            .into_response();
        if let Self::RateLimited { retry_after_secs } = self {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(retry_after_secs));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use http_body_util::BodyExt;

    use super::*;

    async fn body(error: AppError) -> (StatusCode, serde_json::Value) {
        let response = error.into_response();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn errors_have_a_stable_json_shape() {
        let (status, json) = body(AppError::Validation("title is empty".into())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(json["error"]["code"], "validation");
        assert_eq!(json["error"]["message"], "title is empty");
    }

    #[tokio::test]
    async fn internal_details_are_hidden() {
        let (status, json) = body(AppError::internal("connection refused")).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(json["error"]["message"], "internal server error");
    }

    #[tokio::test]
    async fn email_not_verified_is_403_with_its_own_code() {
        let (status, json) = body(AppError::EmailNotVerified).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(json["error"]["code"], "email_not_verified");
    }

    #[tokio::test]
    async fn account_suspended_is_403_with_its_own_code() {
        let (status, json) = body(AppError::AccountSuspended).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(json["error"]["code"], "account_suspended");
    }

    #[tokio::test]
    async fn rate_limited_sets_retry_after() {
        let response = AppError::RateLimited {
            retry_after_secs: 42,
        }
        .into_response();
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(response.headers()["retry-after"], "42");
        let (_, json) = body(AppError::RateLimited {
            retry_after_secs: 42,
        })
        .await;
        assert_eq!(json["error"]["code"], "rate_limited");
    }

    #[test]
    fn missing_rows_become_not_found() {
        assert!(matches!(
            AppError::from(sqlx::Error::RowNotFound),
            AppError::NotFound
        ));
    }
}
