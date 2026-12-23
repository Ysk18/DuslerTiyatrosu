//! The keyed rate limiter (identity auth spec §12, §11.5; SEC-41, SEC-61, SEC-69).

use std::time::Duration;

use identity::{ClientIp, KeyedLimit, Quota, RateLimiter, Rule, ip_limit_key};
use kernel::AppError;

fn retry_after(result: Result<(), AppError>) -> u64 {
    match result {
        Err(AppError::RateLimited { retry_after_secs }) => retry_after_secs,
        other => panic!("expected RateLimited, got {other:?}"),
    }
}

#[test]
fn quota_allows_exactly_the_configured_number() {
    let limits = RateLimiter::new();
    for _ in 0..30 {
        limits.check(Rule::LoginPerIp, "203.0.113.7").unwrap();
    }
    let secs = retry_after(limits.check(Rule::LoginPerIp, "203.0.113.7"));
    assert!((1..=60).contains(&secs), "{secs}");
}

#[test]
fn keys_are_independent() {
    let limit = KeyedLimit::new("test", Quota::per_minute(1));
    limit.check("a").unwrap();
    limit.check("b").unwrap();
    assert!(limit.check("a").is_err());
}

#[test]
fn peek_does_not_consume() {
    let limit = KeyedLimit::new("test", Quota::per_minute(2));
    for _ in 0..5 {
        limit.peek("a").unwrap();
    }
    limit.check("a").unwrap();
    limit.check("a").unwrap();
    assert!(limit.peek("a").is_err());
}

#[test]
fn the_window_slides() {
    let limit = KeyedLimit::new("test", Quota::new(2, Duration::from_millis(200)));
    limit.check("a").unwrap();
    limit.check("a").unwrap();
    assert!(limit.check("a").is_err());
    std::thread::sleep(Duration::from_millis(250));
    limit.check("a").unwrap();
}

#[test]
fn retry_after_is_rounded_up_to_whole_seconds() {
    let limit = KeyedLimit::new("test", Quota::new(1, Duration::from_millis(1500)));
    limit.check("a").unwrap();
    assert_eq!(retry_after(limit.check("a")), 2);
}

#[test]
fn refusals_do_not_extend_the_wait() {
    let limit = KeyedLimit::new("test", Quota::new(1, Duration::from_millis(200)));
    limit.check("a").unwrap();
    for _ in 0..20 {
        assert!(limit.check("a").is_err());
    }
    std::thread::sleep(Duration::from_millis(250));
    limit.check("a").unwrap();
}

#[test]
fn retain_recent_keeps_active_keys() {
    let limit = KeyedLimit::new("test", Quota::new(1, Duration::from_millis(100)));
    limit.check("old").unwrap();
    std::thread::sleep(Duration::from_millis(150));
    limit.check("new").unwrap();
    limit.retain_recent();
    assert_eq!(limit.tracked_keys(), 1);
    assert!(
        limit.check("new").is_err(),
        "the active key keeps its count"
    );
}

#[test]
fn identity_rules_have_the_spec_quotas() {
    let limits = RateLimiter::new();
    let cases = [
        (Rule::LoginPerIp, 30),
        (Rule::LoginFailuresPerEmailIp, 5),
        (Rule::LoginFailuresPerEmail, 50),
        (Rule::RegisterPerIp, 30),
        (Rule::ResendPerEmail, 3),
        (Rule::ResendPerIp, 30),
        (Rule::RefreshPerIp, 30),
        (Rule::PasswordChangePerUser, 5),
        (Rule::UsernameChangePerUser, 5),
        (Rule::ConfirmFailuresPerSession, 5),
        (Rule::ConfirmFailuresPerUser, 50),
        (Rule::WebHandoffPerUser, 10),
        (Rule::WebHandoffRedeemPerIp, 30),
        (Rule::WsTicketPerUser, 30),
        (Rule::ForgotPerEmail, 3),
        (Rule::ForgotPerIp, 30),
        (Rule::ResetPerIp, 30),
        (Rule::GoogleLinkPerSession, 10),
        (Rule::GoogleNewLinkPerUser, 10),
    ];
    for (rule, quota) in cases {
        for _ in 0..quota {
            limits.check(rule, "k").unwrap();
        }
        assert!(limits.check(rule, "k").is_err(), "{rule:?}");
    }
}

#[test]
fn peek_does_not_store_keys() {
    let limit = KeyedLimit::new("test", Quota::per_minute(2));
    limit.peek("never-counted").unwrap();
    assert_eq!(limit.tracked_keys(), 0);
}

#[test]
fn refund_gives_back_one_attempt() {
    let limit = KeyedLimit::new("test", Quota::per_minute(2));
    limit.check("a").unwrap();
    limit.check("a").unwrap();
    assert!(limit.check("a").is_err());
    limit.refund("a");
    limit.check("a").unwrap();
    assert!(limit.check("a").is_err());
}

#[test]
fn refunding_the_last_attempt_forgets_the_key() {
    let limit = KeyedLimit::new("test", Quota::per_minute(2));
    limit.check("a").unwrap();
    limit.refund("a");
    assert_eq!(limit.tracked_keys(), 0);
    limit.refund("never-seen");
    assert_eq!(limit.tracked_keys(), 0);
}

#[test]
fn limit_keys_group_ipv6_by_64_and_unmap_ipv4() {
    // One key for identity's per-IP rules and the global budget of services/api (SR-35).
    let key = |ip: &str| ip_limit_key(ip.parse().unwrap());
    assert_eq!(key("198.51.100.7"), "198.51.100.7");
    assert_ne!(key("198.51.100.7"), key("198.51.100.8"));
    assert_eq!(key("::ffff:198.51.100.7"), "198.51.100.7");
    assert_eq!(key("2001:db8:1:2::1"), key("2001:db8:1:2:ffff::9"));
    assert_eq!(key("2001:db8:1:2::1"), "2001:db8:1:2::/64");
    assert_ne!(key("2001:db8:1:2::1"), key("2001:db8:1:3::1"));
    let client = ClientIp("2001:db8:1:2::1".parse().unwrap());
    assert_eq!(client.limit_key(), key("2001:db8:1:2::1"));
}
