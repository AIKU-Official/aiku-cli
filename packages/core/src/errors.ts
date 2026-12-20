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
    return new OpError("OPS_INVALID_ARGS", z.prettifyError(error), { cause: error });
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
  if (code === "42501") {
    return new OpError("OPS_FORBIDDEN", "데이터베이스가 이 요청을 거절했습니다.", { cause: error });
  }
  if (code === "ECONNREFUSED" || code === "ENOTFOUND" || code === "CONNECT_TIMEOUT") {
    return new OpError(
      "OPS_UNAVAILABLE",
      "데이터베이스에 연결하지 못했습니다. 로컬 스택이 켜져 있는지 확인하세요.",
      { cause: error },
    );
  }
  if (code === "28P01") {
    return new OpError(
      "OPS_UNAVAILABLE",
      "aiku_agent 비밀번호가 맞지 않습니다. aiku-page에서 pnpm db:agent:local을 다시 실행하세요.",
      { cause: error },
    );
  }
  return new OpError("OPS_UNAVAILABLE", "데이터베이스가 요청을 처리하지 못했습니다.", {
    cause: error,
  });
}
