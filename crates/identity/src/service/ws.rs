//! WebSocket tickets, the `/ws` session re-check and the mobile → web hand-off code
//! (identity auth spec §8.4, §8.6, §11.3).

use std::net::IpAddr;

use kernel::{Actor, AppError};
use serde::Serialize;
use time::Duration;
use utoipa::ToSchema;

use super::{
    IdentityService,
    sessions::{IssuedTokens, Me, SessionClient, SessionProof},
};
use crate::{
    rate_limit::{Rule, ip_limit_key},
    store::{sessions, users},
    tokens::{ACCESS_TOKEN_SECS, issue_access_token},
};

const WS_TICKET_SECS: i64 = 30;
const HANDOFF_SECS: i64 = 60;

/// `POST /api/auth/ws-ticket`: connect with `/ws?ticket=…` within 30 seconds.
#[derive(Debug, Serialize, ToSchema)]
pub struct WsTicket {
    pub ticket: String,
    pub expires_in: i64,
}

/// What redeeming a hand-off code did (SR-09).
#[derive(Debug)]
pub enum HandoffRedeemed {
    /// A new web session for a browser that was not logged in.
    Started(Box<IssuedTokens>),
    /// The browser is already logged in as the code's user: it keeps its session (and its
    /// refresh cookie) and gets a new access token for it, as after a refresh.
    Kept {
        access_token: String,
        expires_in: i64,
        user: Box<Me>,
    },
}

/// `POST /api/auth/web-handoff`: open `/stats#code=…` within 60 seconds.
#[derive(Debug, Serialize, ToSchema)]
pub struct WebHandoff {
    pub code: String,
    pub expires_in: i64,
}

impl IdentityService {
    /// A single-use ticket for the WebSocket handshake. At most 30 per minute per user.
    pub fn issue_ws_ticket(&self, actor: &Actor) -> Result<WsTicket, AppError> {
        self.inner
            .limits
            .check(Rule::WsTicketPerUser, &actor.id.to_string())?;
        let now = self.now();
        let ticket =
            self.inner
                .ws_tickets
                .issue(*actor, now, now + Duration::seconds(WS_TICKET_SECS));
        Ok(WsTicket {
            ticket,
            expires_in: WS_TICKET_SECS,
        })
    }

    /// Redeems a ticket before the WebSocket upgrade. Single use, 30 s. Re-checks that the
    /// session is alive and the user not suspended, and returns the actor with the current role.
    /// Errors: `Unauthorized` (unknown, used, expired, session ended), `AccountSuspended`.
    pub async fn redeem_ws_ticket(&self, ticket: &str) -> Result<Actor, AppError> {
        let actor = self
            .inner
            .ws_tickets
            .redeem(ticket, self.now())
            .ok_or(AppError::Unauthorized)?;
        let role = self.check_session(actor.id, actor.session).await?;
        Ok(Actor { role, ..actor })
    }

    /// `Ok` while `actor.session` is alive and the user is not suspended (one indexed query).
    /// `/ws` calls it right after `Hub::connect` and drops the socket on error, which closes the
    /// race with a revocation handled in between (spec §8.4).
    pub async fn ensure_session_active(&self, actor: &Actor) -> Result<(), AppError> {
        self.check_session(actor.id, actor.session)
            .await
            .map(|_| ())
    }

    /// Drops expired WebSocket tickets and hand-off codes (hourly job); returns how many.
    pub fn sweep_ws_tickets(&self) -> usize {
        let now = self.now();
        self.inner.ws_tickets.sweep(now) + self.inner.handoff_codes.sweep(now)
    }

    /// A single-use code with which the browser gets its own session (FR-01.20). Only a session
    /// the app made can issue one (SEC-ID-05): any other gets `NotFound`, before the limit counts
    /// anything, so a stolen web access token cannot be turned into a new web session. (The
    /// route is public in the API contract; the protection is the refusal, not hiding it.)
    pub async fn issue_web_handoff(&self, actor: &Actor) -> Result<WebHandoff, AppError> {
        let mut conn = self.inner.db.acquire().await?;
        let client = sessions::client_of(&mut conn, actor.session.0).await?;
        drop(conn);
        if client.as_deref() != Some(SessionClient::Mobile.as_str()) {
            return Err(AppError::NotFound);
        }
        self.inner
            .limits
            .check(Rule::WebHandoffPerUser, &actor.id.to_string())?;
        let now = self.now();
        let code =
            self.inner
                .handoff_codes
                .issue(*actor, now, now + Duration::seconds(HANDOFF_SECS));
        Ok(WebHandoff {
            code,
            expires_in: HANDOFF_SECS,
        })
    }

    /// Exchanges a hand-off code for a **new** session (the browser is another device), for a
    /// browser that is not logged in. See [`Self::redeem_web_handoff_as`].
    pub async fn redeem_web_handoff(
        &self,
        code: &str,
        user_agent: Option<&str>,
        ip: IpAddr,
    ) -> Result<IssuedTokens, AppError> {
        match self
            .redeem_web_handoff_as(None, code, user_agent, ip)
            .await?
        {
            HandoffRedeemed::Started(tokens) => Ok(*tokens),
            HandoffRedeemed::Kept { .. } => Err(AppError::internal(
                "an anonymous redeem cannot find the browser signed in",
            )),
        }
    }

    /// Redeems a hand-off code for `caller`, the browser's own session when it is logged in
    /// (its bearer). The code is used up in every case. A logged-in browser is never switched to
    /// another account (SR-09, ADR 0036): a code of another user is `Unauthorized`, the answer
    /// of an unknown code, and the browser keeps its session; a code of the same user starts no
    /// second session (`Kept`: a new access token for the caller's own session). Without a caller, a **new** web session whose parent
    /// is the issuing app session (ADR 0036). Errors: `Unauthorized` (unknown, used, expired,
    /// issuing session ended, another user's), `AccountSuspended`.
    pub async fn redeem_web_handoff_as(
        &self,
        caller: Option<&Actor>,
        code: &str,
        user_agent: Option<&str>,
        ip: IpAddr,
    ) -> Result<HandoffRedeemed, AppError> {
        self.inner
            .limits
            .check(Rule::WebHandoffRedeemPerIp, &ip_limit_key(ip))?;
        let actor = self
            .inner
            .handoff_codes
            .redeem(code, self.now())
            .ok_or(AppError::Unauthorized)?;
        self.check_session(actor.id, actor.session).await?;
        if caller.is_some_and(|caller| caller.id != actor.id) {
            return Err(AppError::Unauthorized);
        }
        let mut conn = self.inner.db.acquire().await?;
        let user = users::find_by_id(&mut conn, actor.id.0)
            .await?
            .ok_or(AppError::Unauthorized)?;
        drop(conn);
        if let Some(caller) = caller {
            return Ok(HandoffRedeemed::Kept {
                access_token: issue_access_token(
                    &self.inner.config.jwt_secret,
                    caller.id,
                    caller.session,
                    self.now(),
                ),
                expires_in: ACCESS_TOKEN_SECS,
                user: Box::new(Me::from(&user)),
            });
        }
        // Re-checked under the user row lock, so a reset or logout-all racing this redeem cannot
        // leave the new web session alive. The browser's session is a web one: it cannot issue
        // codes itself.
        self.start_session(
            &user,
            user_agent,
            SessionClient::Web,
            SessionProof::IssuingSession(actor.session),
        )
        .await
        .map(|tokens| HandoffRedeemed::Started(Box::new(tokens)))
    }
}
