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
    expect(() => defineOp({ ...sample, risk: "read" })).toThrow(/:read/);
    expect(() => defineOp({ ...sample, summary: " " })).toThrow(/summary/);
  });
});

describe("defineCatalog", () => {
  it("refuses two operations with one name", () => {
    expect(() => defineCatalog([defineOp(sample), defineOp(sample)])).toThrow(/both called/);
  });
});
