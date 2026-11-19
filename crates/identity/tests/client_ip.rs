//! The client IP behind Caddy (identity auth spec §12, ADR 0015, SEC-41).

use std::net::{IpAddr, SocketAddr};

use axum::{Extension, Router, body::Body, extract::ConnectInfo, http::Request, routing::get};
use http_body_util::BodyExt;
use identity::{ClientIp, TrustedProxies};
use tower::ServiceExt;

async fn ip(ClientIp(ip): ClientIp) -> String {
    ip.to_string()
}

async fn call(peer: Option<&str>, trusted: Option<&str>, headers: &[(&str, &str)]) -> String {
    let mut app = Router::new().route("/", get(ip));
    if let Some(trusted) = trusted {
        app = app.layer(Extension(TrustedProxies::new(vec![
            trusted.parse().unwrap(),
        ])));
    }
    let mut request = Request::get("/");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let mut request = request.body(Body::empty()).unwrap();
    if let Some(peer) = peer {
        let addr: SocketAddr = format!("{peer}:40000").parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(addr));
    }
    let response = app.oneshot(request).await.unwrap();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[tokio::test]
async fn peer_address_is_used_without_a_trusted_proxy() {
    assert_eq!(call(Some("198.51.100.4"), None, &[]).await, "198.51.100.4");
}

#[tokio::test]
async fn x_real_ip_is_used_from_a_trusted_proxy() {
    let got = call(
        Some("172.18.0.5"),
        Some("172.16.0.0/12"),
        &[("x-real-ip", "203.0.113.9")],
    )
    .await;
    assert_eq!(got, "203.0.113.9");
}

#[tokio::test]
async fn x_real_ip_is_ignored_from_an_untrusted_peer() {
    let got = call(
        Some("198.51.100.4"),
        Some("172.16.0.0/12"),
        &[("x-real-ip", "203.0.113.9")],
    )
    .await;
    assert_eq!(got, "198.51.100.4");
}

#[tokio::test]
async fn x_forwarded_for_is_ignored() {
    let got = call(
        Some("172.18.0.5"),
        Some("172.16.0.0/12"),
        &[("x-forwarded-for", "203.0.113.9")],
    )
    .await;
    assert_eq!(got, "172.18.0.5");
}

#[tokio::test]
async fn malformed_x_real_ip_falls_back_to_the_peer() {
    let got = call(
        Some("172.18.0.5"),
        Some("172.16.0.0/12"),
        &[("x-real-ip", "1.2.3.4, 5.6.7.8")],
    )
    .await;
    assert_eq!(got, "172.18.0.5");
}

#[tokio::test]
async fn missing_connect_info_falls_back_to_localhost() {
    let got = call(None, None, &[]).await;
    assert_eq!(got.parse::<IpAddr>().unwrap(), IpAddr::from([127, 0, 0, 1]));
}
