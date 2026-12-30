import { z } from "zod";

/**
 * Why an operation was refused or failed. The database raises the first four
 * (see aiku-page's ops schema migration); OPS_UNAVAILABLE is anything else.
 */
export type OpErrorCode =
  "OPS_FORBIDDEN" | "OPS_NOT_FOUND" | "OPS_AMBIGUOUS" | "OPS_INVALID_ARGS" | "OPS_UNAVAILABLE";

const CODES = new Set<string>([
  "OPS_FORBIDDEN",
  "OPS_NOT_FOUND",
  "OPS_AMBIGUOUS",
  "OPS_INVALID_ARGS",
]);

/** The SQLSTATE and message the database raises a dry run's result with. */
const DRY_RUN = { code: "AK001", message: "OPS_DRY_RUN" } as const;

/**
 * A dry run's answer, when the error is one: a write run with `dry_run: true`
 * raises its would-be result as OPS_DRY_RUN (SQLSTATE AK001) with the result as
 * JSON in DETAIL, so that everything it did rolls back. That is not a failure,
 * and the result is returned as the operation's answer. Undefined otherwise.
 */
export function dryRunResult(error: unknown): unknown {
  const { message, detail, code } = (error ?? {}) as {
    message?: unknown;
    detail?: unknown;
    code?: unknown;
  };
  if (message !== DRY_RUN.message || code !== DRY_RUN.code || typeof detail !== "string") {
    return undefined;
  }
  try {
    return JSON.parse(detail) as unknown;
  } catch {
    return undefined;
  }
}

/** The database's own words for a refusal: its message, then its detail and hint. */
function databaseText(error: unknown): string {
  const { message, detail, hint } = (error ?? {}) as {
    message?: unknown;
    detail?: unknown;
    hint?: unknown;
  };
  return [message, detail, hint]
    .filter((part): part is string => typeof part === "string" && part.trim() !== "")
    .join(" ");
}

/** What the schema found wrong with the arguments; those the operation does not have come first. */
function argumentsText(error: z.ZodError): string {
  const unknown: string[] = [];
  const rest: z.core.$ZodIssue[] = [];
  for (const issue of error.issues) {
    if (issue.code === "unrecognized_keys") unknown.push(...issue.keys);
    else rest.push(issue);
  }
  return [
    ...(unknown.length
      ? [`존재하지 않는 인자입니다: ${unknown.join(", ")}. 인자의 이름을 확인해 주세요.`]
      : []),
    ...(rest.length ? [z.prettifyError({ issues: rest })] : []),
  ].join("\n");
}

/** A refusal or failure, with a message in Korean that says what to do next. */
export class OpError extends Error {
  readonly code: OpErrorCode;

  constructor(code: OpErrorCode, message: string, options?: { cause?: unknown }) {
    super(message, options);
    this.name = "OpError";
    this.code = code;
  }
}

/**
 * Turns whatever an operation threw into an OpError. The database's own codes keep
 * their Korean detail; other errors become OPS_UNAVAILABLE without their text, which
 * can hold SQL or connection details.
 */
export function toOpError(error: unknown): OpError {
  if (error instanceof OpError) return error;
  if (error instanceof z.ZodError) {
    return new OpError("OPS_INVALID_ARGS", argumentsText(error), { cause: error });
  }
  const { message, detail, code } = (error ?? {}) as {
    message?: unknown;
    detail?: unknown;
    code?: unknown;
  };
  if (typeof message === "string" && CODES.has(message)) {
    return new OpError(message as OpErrorCode, typeof detail === "string" ? detail : message, {
      cause: error,
    });
  }
  if (code === "40001") {
    return new OpError(
      "OPS_INVALID_ARGS",
      "이후의 변경이 같은 행을 수정하여 되돌릴 수 없습니다. 최근 변경부터 되돌려야 합니다.",
      { cause: error },
    );
  }
  // Integrity (class 23) and data (class 22) errors say what about the arguments
  // the database refused: a duplicate, a missing reference, a trigger's code such
  // as SESSION_NUMBER_REQUIRED with its hint. They name tables and values the
  // caller sent, never connection details, so their text is passed on.
  if (typeof code === "string" && /^2[23]/.test(code)) {
    return new OpError("OPS_INVALID_ARGS", databaseText(error), { cause: error });
  }
  if (code === "42501") {
    return new OpError("OPS_FORBIDDEN", "데이터베이스가 요청을 거부했습니다.", { cause: error });
  }
  if (code === "ECONNREFUSED" || code === "ENOTFOUND" || code === "CONNECT_TIMEOUT") {
    return new OpError(
      "OPS_UNAVAILABLE",
      "데이터베이스에 연결하지 못했습니다. 로컬 스택의 실행 상태를 확인하세요.",
      { cause: error },
    );
  }
  if (code === "28P01") {
    return new OpError(
      "OPS_UNAVAILABLE",
      "aiku_agent 비밀번호가 일치하지 않습니다. aiku-page에서 pnpm db:agent:local을 다시 실행하세요.",
      { cause: error },
    );
  }
  return new OpError("OPS_UNAVAILABLE", "데이터베이스가 요청을 처리하지 못했습니다.", {
    cause: error,
  });
}
