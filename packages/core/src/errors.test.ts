import { describe, expect, it } from "vitest";
import { z } from "zod";
import { dryRunResult, OpError, toOpError } from "./errors";

describe("toOpError", () => {
  it("keeps the database's code and Korean detail", () => {
    const error = toOpError({ message: "OPS_AMBIGUOUS", detail: "두 명입니다.", code: "P0003" });
    expect(error).toBeInstanceOf(OpError);
    expect(error).toMatchObject({ code: "OPS_AMBIGUOUS", message: "두 명입니다." });
  });

  it("treats a refused privilege as forbidden", () => {
    expect(toOpError({ message: "permission denied for table members", code: "42501" }).code).toBe(
      "OPS_FORBIDDEN",
    );
  });

  it("reports arguments that fail the schema", () => {
    const result = z.object({ query: z.string() }).safeParse({});
    expect(toOpError(result.error).code).toBe("OPS_INVALID_ARGS");
  });

  it("does not pass on the text of unexpected errors", () => {
    const error = toOpError(new Error('relation "secret_table" does not exist'));
    expect(error.code).toBe("OPS_UNAVAILABLE");
    expect(error.message).not.toContain("secret_table");
  });

  it("passes on what the database said about refused data", () => {
    const error = toOpError({
      message: "SESSION_NUMBER_REQUIRED",
      detail: "세미나 일정에는 회차가 필요합니다.",
      hint: "number를 주세요.",
      code: "23514",
    });
    expect(error).toMatchObject({
      code: "OPS_INVALID_ARGS",
      message: "SESSION_NUMBER_REQUIRED 세미나 일정에는 회차가 필요합니다. number를 주세요.",
    });
    expect(toOpError({ message: "invalid input syntax for type date", code: "22007" }).code).toBe(
      "OPS_INVALID_ARGS",
    );
  });

  it("explains an undo refused because a later change touched the same rows", () => {
    const error = toOpError({ message: "ADMIN_REVERT_STALE: point_events", code: "40001" });
    expect(error.code).toBe("OPS_INVALID_ARGS");
    expect(error.message).toMatch(/최근 변경부터/);
    expect(error.message).not.toContain("point_events");
  });
});

describe("dryRunResult", () => {
  it("reads a dry run's plan from the error the database raised", () => {
    const plan = { dry_run: true, count: 2, rows_changed: 3, tables: ["point_events"] };
    expect(
      dryRunResult({ message: "OPS_DRY_RUN", code: "AK001", detail: JSON.stringify(plan) }),
    ).toEqual(plan);
  });

  it("is undefined for any other error", () => {
    expect(dryRunResult({ message: "OPS_INVALID_ARGS", code: "22023", detail: "{}" })).toBe(
      undefined,
    );
    expect(dryRunResult({ message: "OPS_DRY_RUN", code: "P0001", detail: "{}" })).toBe(undefined);
    expect(dryRunResult({ message: "OPS_DRY_RUN", code: "AK001", detail: "not json" })).toBe(
      undefined,
    );
    expect(dryRunResult(new Error("boom"))).toBe(undefined);
    expect(dryRunResult(undefined)).toBe(undefined);
  });
});
