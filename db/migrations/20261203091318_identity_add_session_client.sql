-- Which client a session was made for (authz-hardening, SEC-ID-05): `mobile` when the login sent
-- `X-Client: mobile` (refresh token in the body), else `web` (refresh token in a cookie). Only a
-- `mobile` session may issue a web hand-off code, so a stolen web access token cannot become a
-- new web session. Sessions made before this column count as `web` (fails closed: an app user
-- logs in again to open the statistics page).
ALTER TABLE identity.sessions
    ADD COLUMN client text NOT NULL DEFAULT 'web' CHECK (client IN ('web', 'mobile'));
