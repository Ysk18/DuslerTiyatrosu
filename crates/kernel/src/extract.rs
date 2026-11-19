//! Request extractors that answer with the error contract (ADR 0022).

use axum::{
    Json,
    extract::{FromRequest, Request, rejection::JsonRejection},
};
use serde::de::DeserializeOwned;

use crate::AppError;

/// A JSON request body. Use it instead of `axum::Json` for request bodies: a missing or wrong
/// `Content-Type`, invalid JSON or missing fields answer `422 validation` in the error contract
/// (`{"error": {"code", "message"}}`), never axum's plain-text rejection. The message never
/// quotes the body, which may hold a password. Responses keep using `axum::Json`.
#[derive(Debug, Clone, Copy, Default)]
pub struct JsonBody<T>(pub T);

impl<T, S> FromRequest<S> for JsonBody<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(AppError::Validation(message(&rejection).to_owned())),
        }
    }
}

fn message(rejection: &JsonRejection) -> &'static str {
    match rejection {
        JsonRejection::MissingJsonContentType(_) => {
            "expected a JSON body with Content-Type: application/json"
        }
        JsonRejection::JsonSyntaxError(_) => "the body is not valid JSON",
        JsonRejection::JsonDataError(_) => "the body is missing a field or has a wrong value",
        _ => "the body could not be read",
    }
}

#[cfg(test)]
mod tests {
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode},
        routing::post,
    };
    use http_body_util::BodyExt;
    use serde::Deserialize;
    use tower::ServiceExt;

    use super::*;

    #[derive(Deserialize)]
    struct Login {
        email: String,
        #[allow(dead_code, reason = "only deserialised")]
        password: String,
    }

    async fn handler(JsonBody(login): JsonBody<Login>) -> String {
        login.email
    }

    async fn call(
        content_type: Option<&str>,
        body: &str,
    ) -> (StatusCode, serde_json::Value, String) {
        let app = Router::new().route("/", post(handler));
        let mut request = Request::post("/");
        if let Some(content_type) = content_type {
            request = request.header("content-type", content_type);
        }
        let response = app
            .oneshot(request.body(Body::from(body.to_owned())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        let json = serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
        (status, json, text)
    }

    #[tokio::test]
    async fn valid_body_reaches_the_handler() {
        let (status, _, text) = call(
            Some("application/json"),
            r#"{"email":"a@b.test","password":"x"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(text, "a@b.test");
    }

    #[tokio::test]
    async fn rejections_use_the_error_contract() {
        for (content_type, body) in [
            (Some("application/json"), r#"{"email":"a@b.test"}"#),
            (Some("application/json"), "{not json"),
            (None, r#"{"email":"a@b.test","password":"x"}"#),
            (Some("text/plain"), r#"{"email":"a@b.test","password":"x"}"#),
        ] {
            let (status, json, text) = call(content_type, body).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}: {text}");
            assert_eq!(json["error"]["code"], "validation", "{body}: {text}");
            assert!(
                json["error"]["message"]
                    .as_str()
                    .is_some_and(|m| !m.is_empty())
            );
        }
    }

    #[tokio::test]
    async fn rejections_never_echo_values() {
        // serde's messages can quote the offending value, which may be a password.
        let (_, _, text) = call(
            Some("application/json"),
            r#"{"email":"a@b.test","password":123456789}"#,
        )
        .await;
        assert!(!text.contains("123456789"), "{text}");
    }
}
