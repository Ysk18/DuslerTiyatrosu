/**
 * Every failed API call ends in one `ApiError`, so screens handle errors in one way.
 *
 * `code` is the API's error code (`validation`, `not_found`, `conflict`, `unauthorized`,
 * `account_suspended`, `email_not_verified`, `rate_limited`, …), `network` when the server
 * cannot be reached (`status` 0), or `unknown` when the answer has no error body.
 */
export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  /** Seconds to wait before trying again, from `Retry-After` (sent with `429`). */
  readonly retryAfterSeconds: number | undefined;

  constructor(status: number, code: string, message: string, retryAfterSeconds?: number) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.code = code;
    this.retryAfterSeconds = retryAfterSeconds;
  }
}

/** The error shape every API error uses: `{"error": {"code": "...", "message": "..."}}`. */
interface ErrorBody {
  error: { code: string; message: string };
}

function isErrorBody(body: unknown): body is ErrorBody {
  if (typeof body !== 'object' || body === null || !('error' in body)) return false;
  const error = (body as { error: unknown }).error;
  return (
    typeof error === 'object' &&
    error !== null &&
    typeof (error as { code?: unknown }).code === 'string' &&
    typeof (error as { message?: unknown }).message === 'string'
  );
}

/** Reads a failed answer into an `ApiError`. */
export async function errorFromResponse(response: Response): Promise<ApiError> {
  let code = 'unknown';
  let message = `The request failed (${response.status}).`;
  try {
    const body: unknown = await response.json();
    if (isErrorBody(body)) {
      code = body.error.code;
      message = body.error.message;
    }
  } catch {
    // Not JSON (for example a proxy error page): keep the generic error.
  }
  const retryAfter = response.headers.get('Retry-After');
  const retryAfterSeconds =
    retryAfter !== null && /^\d+$/.test(retryAfter) ? Number(retryAfter) : undefined;
  return new ApiError(response.status, code, message, retryAfterSeconds);
}

export const networkError = () =>
  new ApiError(0, 'network', 'The server cannot be reached. Check your connection.');
