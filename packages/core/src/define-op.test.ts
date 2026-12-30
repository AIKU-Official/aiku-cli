import { describe, expect, it } from "vitest";
import { z } from "zod";

import { defineCatalog, defineOp } from "./index";

const sample = {
  name: "attendance.bulk_set",
  summary: "한 회차에서 여러 회원의 출결을 바꾼다",
  capability: "attendance:write",
  risk: "low",
  input: z.object({ session: z.string() }),
  rpc: "attendance_bulk_set",
} as const;

describe("defineOp", () => {
  it("adds the tool name and the CLI words", () => {
    const op = defineOp(sample);
    expect(op.toolName).toBe("attendance_bulk_set");
    expect(op.command).toEqual(["attendance", "bulk-set"]);
    expect(Object.isFrozen(op)).toBe(true);
  });

  it("takes a third word for an area's sub-area", () => {
    const op = defineOp({
      ...sample,
      name: "points.entries.bulk_add",
      rpc: "points_entries_bulk_add",
    });
    expect(op.toolName).toBe("points_entries_bulk_add");
    expect(op.command).toEqual(["points", "entries", "bulk-add"]);
  });

  it("refuses malformed definitions", () => {
    expect(() => defineOp({ ...sample, name: "Attendance" })).toThrow(/area.action/);
    expect(() => defineOp({ ...sample, name: "a.b.c.d" })).toThrow(/area.sub.action/);
    expect(() => defineOp({ ...sample, name: "attendance..set" })).toThrow(/area.action/);
    expect(() => defineOp({ ...sample, rpc: "ops.attendance; drop" })).toThrow(/rpc/);
    expect(() => defineOp({ ...sample, capability: "attendance" })).toThrow(/capability/);
    expect(() => defineOp({ ...sample, capability: "attendance:decide" })).toThrow(/capability/);
    expect(() => defineOp({ ...sample, risk: "read" })).toThrow(/:read/);
    expect(() => defineOp({ ...sample, summary: " " })).toThrow(/summary/);
  });

  it("is destructive when it says so, always at high risk, and never when it reads", () => {
    expect(defineOp(sample).destructive).toBe(false);
    expect(defineOp({ ...sample, destructive: true }).destructive).toBe(true);
    expect(defineOp({ ...sample, risk: "high" }).destructive).toBe(true);
    expect(() => defineOp({ ...sample, risk: "high", destructive: false })).toThrow(/high/);
    expect(() =>
      defineOp({ ...sample, risk: "read", capability: "attendance:read", destructive: true }),
    ).toThrow(/cannot be destructive/);
  });

  it("refuses an argument it does not have, and says so in its schema", () => {
    const op = defineOp({
      ...sample,
      input: z.object({
        session: z.string(),
        dry_run: z.boolean().optional(),
        rows: z.array(z.object({ number: z.number() })).optional(),
      }),
    });
    expect(op.input.safeParse({ session: "1", dryRun: true }).success).toBe(false);
    expect(z.toJSONSchema(op.input, { io: "input" })).toMatchObject({
      additionalProperties: false,
    });
    // At the top level only: a row may come back with what an answer gave with it.
    expect(op.input.parse({ session: "1", rows: [{ number: 1, label: "1회" }] })).toEqual({
      session: "1",
      rows: [{ number: 1 }],
    });
  });

  it("takes uploads only in its own arguments, and only for a write", () => {
    const upload = { arg: "files", many: true, kind: "pdf" } as const;
    expect(() => defineOp({ ...sample, uploads: [upload] })).toThrow(/not in its input/);
    const withFiles = {
      ...sample,
      input: z.object({ session: z.string(), files: z.array(z.string()) }),
    };
    expect(defineOp({ ...withFiles, uploads: [upload] }).uploads).toEqual([upload]);
    expect(() =>
      defineOp({ ...withFiles, risk: "read", capability: "attendance:read", uploads: [upload] }),
    ).toThrow(/cannot take uploads/);
  });
});

describe("defineCatalog", () => {
  it("refuses two operations with one name", () => {
    expect(() => defineCatalog([defineOp(sample), defineOp(sample)])).toThrow(/both called/);
  });
});
