REST API of the Solaris social film platform. The guide `docs/api.md` in the repository explains everything below in full, plus the live connection (`/ws`), which this page cannot show.

- **Log in:** `POST /api/auth/login` answers an access token for 15 minutes. Send it as `Authorization: Bearer <token>` (the **Authorize** button here). Operations with a lock need it; "Login is optional" ones answer guests too. `POST /api/auth/refresh` gives a new one: the web sends its `HttpOnly` cookie, the app sends `X-Client: mobile` and the refresh token in the body. Refresh tokens work once.
- **Errors** always look like `{"error": {"code": "not_found", "message": "…"}}`; the message can be shown to users. A thing the caller may not see answers `404`, the same as one that does not exist.
- **Pages** start at `page=1`; ask for the next while `has_more` is `true`.
- **Limits:** `429 rate_limited` with `Retry-After: <seconds>`.
- **Times** are RFC 3339 in UTC; field names are `snake_case`.
