/**
 * Shape of every error crossing the Rust -> JS boundary.
 * Mirrors `AppError` in `src-tauri/src/error.rs` — keep both in sync.
 */
export interface GitSafeErrorPayload {
  code: string;
  message: string;
  retryable: boolean;
  details?: unknown;
}

export class GitSafeError extends Error {
  readonly code: string;
  readonly retryable: boolean;
  readonly details: unknown;

  constructor(payload: GitSafeErrorPayload) {
    super(payload.message);
    this.name = "GitSafeError";
    this.code = payload.code;
    this.retryable = payload.retryable;
    this.details = payload.details;
  }
}

function isGitSafeErrorPayload(value: unknown): value is GitSafeErrorPayload {
  if (typeof value !== "object" || value === null) return false;
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate["code"] === "string" &&
    typeof candidate["message"] === "string" &&
    typeof candidate["retryable"] === "boolean"
  );
}

/**
 * Normalises anything thrown by Tauri into a `GitSafeError`, so components
 * never have to parse error strings or defend against `unknown`.
 */
export function toGitSafeError(cause: unknown): GitSafeError {
  if (cause instanceof GitSafeError) return cause;
  if (isGitSafeErrorPayload(cause)) return new GitSafeError(cause);

  const message =
    cause instanceof Error
      ? cause.message
      : typeof cause === "string"
        ? cause
        : "Unknown error";

  return new GitSafeError({ code: "unknown", message, retryable: false });
}
