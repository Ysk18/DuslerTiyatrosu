//! Keyed rate limits and the client IP (identity auth spec §11.5 and §12; ADR 0015, 0021).
//!
//! Any crate that depends on identity uses [`KeyedLimit`] for its own rules and [`ClientIp`] to
//! key them by the caller's address, through [`ClientIp::limit_key`] ([`ip_limit_key`]). A refusal is `AppError::RateLimited { retry_after_secs }`
//! (`429` + `Retry-After`).

use std::{
    collections::{HashMap, VecDeque},
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::request::Parts,
};
use ipnet::IpNet;
use kernel::AppError;

/// At most `limit` attempts per key in any `period` (a sliding window).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quota {
    limit: u32,
    period: Duration,
}

impl Quota {
    pub const fn new(limit: u32, period: Duration) -> Self {
        assert!(limit > 0, "a quota allows at least one attempt");
        Self { limit, period }
    }

    pub const fn per_minute(limit: u32) -> Self {
        Self::new(limit, Duration::from_secs(60))
    }

    pub const fn per_hour(limit: u32) -> Self {
        Self::new(limit, Duration::from_secs(60 * 60))
    }

    pub const fn per_day(limit: u32) -> Self {
        Self::new(limit, Duration::from_secs(24 * 60 * 60))
    }
}

/// One rate-limit rule: a [`Quota`] per key (an IP address, a user id, a normalised e-mail).
///
/// In memory, per API instance (ADR 0015). Each key keeps at most `limit` timestamps; call
/// [`KeyedLimit::retain_recent`] from an hourly job to forget idle keys. Cheap to clone.
#[derive(Clone)]
pub struct KeyedLimit {
    name: &'static str,
    quota: Quota,
    keys: Arc<Mutex<HashMap<String, VecDeque<Instant>>>>,
}

impl KeyedLimit {
    /// `name` appears in the log line of a refusal (the key never does).
    pub fn new(name: &'static str, quota: Quota) -> Self {
        Self {
            name,
            quota,
            keys: Arc::default(),
        }
    }

    /// Counts one attempt for `key`. Over the quota → `RateLimited`; a refusal is not counted.
    pub fn check(&self, key: &str) -> Result<(), AppError> {
        self.attempt(key, true)
    }

    /// Like [`Self::check`] without counting. For rules where only failures count, prefer
    /// `check` before the attempt and [`Self::refund`] after a success: `peek` then a later
    /// `check` lets concurrent attempts all pass the peek and overshoot the quota.
    pub fn peek(&self, key: &str) -> Result<(), AppError> {
        self.attempt(key, false)
    }

    /// Gives back one counted attempt of `key` (the newest), for rules where only failures
    /// count: `check` before the attempt, `refund` once it succeeded. A key left with no attempts
    /// is forgotten.
    pub fn refund(&self, key: &str) {
        let mut keys = self.keys.lock().expect("rate limit lock");
        if let Some(hits) = keys.get_mut(key) {
            hits.pop_back();
            if hits.is_empty() {
                keys.remove(key);
            }
        }
    }

    /// Drops keys with no attempt inside the window.
    pub fn retain_recent(&self) {
        let now = Instant::now();
        let mut keys = self.keys.lock().expect("rate limit lock");
        keys.retain(|_, hits| {
            prune(hits, now, self.quota.period);
            !hits.is_empty()
        });
    }

    /// Number of keys in memory (tests, metrics).
    pub fn tracked_keys(&self) -> usize {
        self.keys.lock().expect("rate limit lock").len()
    }

    fn attempt(&self, key: &str, count: bool) -> Result<(), AppError> {
        let now = Instant::now();
        let mut keys = self.keys.lock().expect("rate limit lock");
        // `peek` never stores a key: only counted attempts take memory.
        let hits = if count {
            keys.entry(key.to_owned()).or_default()
        } else {
            match keys.get_mut(key) {
                Some(hits) => hits,
                None => return Ok(()),
            }
        };
        prune(hits, now, self.quota.period);
        if hits.len() >= self.quota.limit as usize {
            let oldest = hits.front().copied().unwrap_or(now);
            let wait = (oldest + self.quota.period).saturating_duration_since(now);
            let retry_after_secs = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
            tracing::info!(limit = self.name, "rate limit refused");
            return Err(AppError::RateLimited {
                retry_after_secs: retry_after_secs.max(1),
            });
        }
        if count {
            hits.push_back(now);
        }
        Ok(())
    }
}

fn prune(hits: &mut VecDeque<Instant>, now: Instant, period: Duration) {
    while hits
        .front()
        .is_some_and(|hit| now.duration_since(*hit) >= period)
    {
        hits.pop_front();
    }
}

/// The rules of identity's own routes (spec §12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rule {
    /// Failed logins per IP (SR-07, ADR 0035): counted and refunded like
    /// [`Rule::LoginFailuresPerEmailIp`], so a classroom behind one address can log in.
    LoginPerIp,
    /// Failed logins per e-mail and client address together (the key is the e-mail, a space and
    /// the address's [`ip_limit_key`]), so someone else's failures do not keep the owner out
    /// (SR-10, ADR 0035). Only failures count: `check` before verifying, `refund` after correct
    /// credentials.
    LoginFailuresPerEmailIp,
    /// Failed logins per e-mail from every address: the ceiling across addresses (ADR 0035).
    /// Counted and refunded like [`Rule::LoginFailuresPerEmailIp`].
    LoginFailuresPerEmail,
    /// Classroom-sized (SR-07): the per-address budgets limit the mail.
    RegisterPerIp,
    /// Resend and the "attempt" notice (E-02) share it; silent.
    ResendPerEmail,
    /// Classroom-sized and not silent: a refusal is `429` (SR-07).
    ResendPerIp,
    /// Failed refreshes per IP (an unknown, used or expired token, a dead session): counted
    /// before the lookup and refunded after a rotation, so successful rotations never count
    /// (SR-07, ADR 0035).
    RefreshPerIp,
    /// Password changes per user, counted once the current password is right (each one mails
    /// E-04); wrong ones count in [`Rule::ConfirmFailuresPerSession`] instead (SR-01, ADR 0038).
    PasswordChangePerUser,
    UsernameChangePerUser,
    /// Wrong passwords (or Google confirmations) of one session, together for a password change,
    /// an account deletion and a staff role change: counted before the check, given back when it
    /// is right. Per session, so a session someone else holds cannot keep the owner out (SR-01,
    /// ADR 0038).
    ConfirmFailuresPerSession,
    /// The same failures of every session of a user: the ceiling across sessions, above what one
    /// session can reach (ADR 0038). Counted and refunded with [`Rule::ConfirmFailuresPerSession`].
    ConfirmFailuresPerUser,
    WebHandoffPerUser,
    WebHandoffRedeemPerIp,
    WsTicketPerUser,
    /// Forgot-password mails per address; silent (still `202`).
    ForgotPerEmail,
    /// Forgot-password requests per IP; classroom-sized and not silent: a refusal is `429`
    /// (SR-07).
    ForgotPerIp,
    /// Reset attempts per IP. The spec lists no reset rule; modelled on hand-off redeem, the
    /// other anonymous route that redeems a single-use token.
    ResetPerIp,
    /// Blocks per user (authz-policy); unblocking is not limited.
    BlockPerUser,
    /// Privacy setting changes per user (authz-policy).
    PrivacyChangePerUser,
    /// Google sign-ins per IP (spec §12: with refresh; passkey login is not built, ADR 0032).
    GooglePerIp,
    /// Google link attempts per session, every one (SR-01, ADR 0038): repeats and junk tokens of
    /// one session cost no other session anything. Unlink has no rule of its own.
    GoogleLinkPerSession,
    /// New Google links per user (they send E-05): counted just before the link is written, given
    /// back when the write fails, so repeats and refusals never count (SR-01, ADR 0038).
    GoogleNewLinkPerUser,
    /// Username availability checks per IP (BG-ID-01).
    UsernameCheckPerIp,
    /// Password strength previews per IP (BG-ID-02).
    PasswordStrengthPerIp,
}

impl Rule {
    const ALL: [Rule; 24] = [
        Rule::LoginPerIp,
        Rule::LoginFailuresPerEmailIp,
        Rule::LoginFailuresPerEmail,
        Rule::RegisterPerIp,
        Rule::ResendPerEmail,
        Rule::ResendPerIp,
        Rule::RefreshPerIp,
        Rule::PasswordChangePerUser,
        Rule::UsernameChangePerUser,
        Rule::ConfirmFailuresPerSession,
        Rule::ConfirmFailuresPerUser,
        Rule::WebHandoffPerUser,
        Rule::WebHandoffRedeemPerIp,
        Rule::WsTicketPerUser,
        Rule::ForgotPerEmail,
        Rule::ForgotPerIp,
        Rule::ResetPerIp,
        Rule::BlockPerUser,
        Rule::PrivacyChangePerUser,
        Rule::GooglePerIp,
        Rule::GoogleLinkPerSession,
        Rule::GoogleNewLinkPerUser,
        Rule::UsernameCheckPerIp,
        Rule::PasswordStrengthPerIp,
    ];

    fn spec(self) -> (&'static str, Quota) {
        match self {
            Rule::LoginPerIp => ("login_per_ip", Quota::per_minute(30)),
            Rule::LoginFailuresPerEmailIp => (
                "login_failures_per_email_ip",
                Quota::new(5, Duration::from_secs(15 * 60)),
            ),
            Rule::LoginFailuresPerEmail => ("login_failures_per_email", Quota::per_hour(50)),
            Rule::RegisterPerIp => ("register_per_ip", Quota::per_hour(30)),
            Rule::ResendPerEmail => ("resend_per_email", Quota::per_hour(3)),
            Rule::ResendPerIp => ("resend_per_ip", Quota::per_hour(30)),
            Rule::RefreshPerIp => ("refresh_per_ip", Quota::per_minute(30)),
            Rule::PasswordChangePerUser => (
                "password_change_per_user",
                Quota::new(5, Duration::from_secs(15 * 60)),
            ),
            Rule::UsernameChangePerUser => ("username_change_per_user", Quota::per_day(5)),
            Rule::ConfirmFailuresPerSession => (
                "confirm_failures_per_session",
                Quota::new(5, Duration::from_secs(15 * 60)),
            ),
            Rule::ConfirmFailuresPerUser => ("confirm_failures_per_user", Quota::per_hour(50)),
            Rule::WebHandoffPerUser => ("web_handoff_per_user", Quota::per_minute(10)),
            Rule::WebHandoffRedeemPerIp => ("web_handoff_redeem_per_ip", Quota::per_minute(30)),
            Rule::WsTicketPerUser => ("ws_ticket_per_user", Quota::per_minute(30)),
            Rule::ForgotPerEmail => ("forgot_per_email", Quota::per_hour(3)),
            Rule::ForgotPerIp => ("forgot_per_ip", Quota::per_hour(30)),
            Rule::ResetPerIp => ("reset_per_ip", Quota::per_minute(30)),
            Rule::BlockPerUser => ("block_per_user", Quota::per_hour(30)),
            Rule::PrivacyChangePerUser => ("privacy_change_per_user", Quota::per_hour(60)),
            Rule::GooglePerIp => ("google_per_ip", Quota::per_minute(30)),
            Rule::GoogleLinkPerSession => ("google_link_per_session", Quota::per_hour(10)),
            Rule::GoogleNewLinkPerUser => ("google_new_link_per_user", Quota::per_hour(10)),
            Rule::UsernameCheckPerIp => ("username_check_per_ip", Quota::per_minute(60)),
            Rule::PasswordStrengthPerIp => ("password_strength_per_ip", Quota::per_minute(60)),
        }
    }
}

/// Identity's rules, one [`KeyedLimit`] each. Cheap to clone.
#[derive(Clone)]
pub struct RateLimiter {
    limits: Arc<HashMap<Rule, KeyedLimit>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        let limits = Rule::ALL
            .into_iter()
            .map(|rule| {
                let (name, quota) = rule.spec();
                (rule, KeyedLimit::new(name, quota))
            })
            .collect();
        Self {
            limits: Arc::new(limits),
        }
    }

    pub fn check(&self, rule: Rule, key: &str) -> Result<(), AppError> {
        self.limits[&rule].check(key)
    }

    pub fn peek(&self, rule: Rule, key: &str) -> Result<(), AppError> {
        self.limits[&rule].peek(key)
    }

    pub fn refund(&self, rule: Rule, key: &str) {
        self.limits[&rule].refund(key);
    }

    /// Counts one attempt in each rule, in order. The first refusal gives back the attempts
    /// already counted, so a refused request counts in none of them.
    pub fn check_all<K: AsRef<str>>(&self, checks: &[(Rule, K)]) -> Result<(), AppError> {
        for (done, (rule, key)) in checks.iter().enumerate() {
            if let Err(refused) = self.check(*rule, key.as_ref()) {
                self.refund_all(&checks[..done]);
                return Err(refused);
            }
        }
        Ok(())
    }

    /// Gives back one attempt in each rule ([`Self::refund`]).
    pub fn refund_all<K: AsRef<str>>(&self, checks: &[(Rule, K)]) {
        for (rule, key) in checks {
            self.refund(*rule, key.as_ref());
        }
    }

    pub fn retain_recent(&self) {
        self.limits.values().for_each(KeyedLimit::retain_recent);
    }

    /// Keys in memory for `rule` (tests, metrics).
    pub fn tracked_keys(&self, rule: Rule) -> usize {
        self.limits[&rule].tracked_keys()
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

/// The key every per-IP limit counts a caller by, identity's rules and the global request budget
/// of `services/api` alike (SR-35, #288): an IPv4 address, or the /64 of an IPv6 address (one
/// host usually owns a whole /64, so single addresses would give it endless budgets). An
/// IPv4-mapped IPv6 address counts as the IPv4 address.
pub fn ip_limit_key(ip: IpAddr) -> String {
    match ip.to_canonical() {
        IpAddr::V4(ip) => ip.to_string(),
        IpAddr::V6(ip) => {
            let [a, b, c, d, ..] = ip.segments();
            format!("{a:x}:{b:x}:{c:x}:{d:x}::/64")
        }
    }
}

/// `TRUSTED_PROXIES` as a request extension; `services/api` adds it to `/api`.
#[derive(Debug, Clone, Default)]
pub struct TrustedProxies(Arc<[IpNet]>);

impl TrustedProxies {
    pub fn new(proxies: Vec<IpNet>) -> Self {
        Self(proxies.into())
    }

    fn contains(&self, ip: IpAddr) -> bool {
        self.0.iter().any(|net| net.contains(&ip))
    }
}

/// The caller's IP address (ADR 0015): the TCP peer, or `X-Real-IP` when the peer is a trusted
/// proxy (Caddy overwrites that header). `X-Forwarded-For` is never read. Works with any router
/// state. Without `ConnectInfo` (tests) it is `127.0.0.1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientIp(pub IpAddr);

impl ClientIp {
    /// The key of a per-IP limit for this caller ([`ip_limit_key`]).
    pub fn limit_key(self) -> String {
        ip_limit_key(self.0)
    }
}

impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map_or(IpAddr::from([127, 0, 0, 1]), |info| info.0.ip());
        let trusted = parts
            .extensions
            .get::<TrustedProxies>()
            .is_some_and(|proxies| proxies.contains(peer));
        if trusted {
            let real = parts
                .headers
                .get("x-real-ip")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.trim().parse::<IpAddr>().ok());
            if let Some(real) = real {
                return Ok(Self(real));
            }
        }
        Ok(Self(peer))
    }
}
