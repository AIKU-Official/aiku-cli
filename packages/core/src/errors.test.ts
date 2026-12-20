import { describe, expect, it } from "vitest";
import { z } from "zod";
import { OpError, toOpError } from "./errors";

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
});
