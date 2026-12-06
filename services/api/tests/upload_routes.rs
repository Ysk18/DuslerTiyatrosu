//! The upload routes of `limits.rs` (ADR 0028, identity auth spec §28) are exactly the
//! operations of the contract whose body is not JSON. A new upload route (one with its own
//! `DefaultBodyLimit`, `services/api/CLAUDE.md`) fails here until it gets the upload time too,
//! and a route that stops taking a file loses it.

use std::collections::BTreeSet;

fn is_json(content_type: &str) -> bool {
    content_type == "application/json"
        || (content_type.starts_with("application/") && content_type.ends_with("+json"))
}

#[test]
fn the_upload_routes_are_the_operations_with_a_body_that_is_not_json() {
    let doc = serde_json::to_value(api::openapi::document()).unwrap();
    let mut documented = BTreeSet::new();
    for (path, item) in doc["paths"].as_object().unwrap() {
        for (method, operation) in item.as_object().unwrap() {
            let Some(content) = operation["requestBody"]["content"].as_object() else {
                continue;
            };
            if content.keys().any(|content_type| !is_json(content_type)) {
                documented.insert((method.to_uppercase(), path.clone()));
            }
        }
    }
    let uploads: BTreeSet<(String, String)> = api::limits::UPLOAD_ROUTES
        .iter()
        .map(|(method, path)| (method.to_string(), (*path).to_owned()))
        .collect();
    assert_eq!(uploads, documented);
    assert!(
        documented.contains(&("PUT".to_owned(), "/api/profiles/me/photo".to_owned())),
        "{documented:?}"
    );
    // `limits.rs` compares the path as sent: a path parameter would need a template match there.
    for (_, path) in &uploads {
        assert!(!path.contains('{'), "{path} has a parameter");
    }
}
