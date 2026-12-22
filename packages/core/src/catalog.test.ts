import { describe, expect, it } from "vitest";
import { z } from "zod";
import { catalog } from "./index";

describe("catalog", () => {
  it("marks every write with a write capability, a risk and a dry run", () => {
    expect(catalog.length).toBeGreaterThan(0);
    for (const op of catalog) {
      if (op.risk === "read") {
        expect(op.capability, op.name).toMatch(/:read$/);
        continue;
      }
      expect(op.capability, op.name).toMatch(/:write$/);
      expect(["low", "high"], op.name).toContain(op.risk);
      expect(Object.keys(op.input.shape), op.name).toContain("dry_run");
    }
  });

  it("has the writes of points and history", () => {
    const writes = catalog.filter((op) => op.risk !== "read").map((op) => op.name);
    expect(writes).toEqual(
      expect.arrayContaining(["points.add", "points.remove", "points.reset", "history.undo"]),
    );
  });

  it("marks only what cannot be undone as high risk", () => {
    const high = catalog.filter((op) => op.risk === "high");
    expect(high.map((op) => op.name)).toEqual(["history.clear"]);
    const [clear] = high;
    expect(clear!.capability).toBe("history:write");
    expect(Object.keys(clear!.input.shape)).toEqual(["dry_run"]);
    expect(clear!.summary).toContain("되돌릴 수 없습니다");
    expect(clear!.summary).toContain("동의했을 때만");
  });

  it("reads the change history a page at a time", () => {
    const list = catalog.find((op) => op.name === "history.list")!;
    expect(list.input.parse({})).toEqual({});
    expect(list.input.parse({ limit: 10, page: 2 })).toEqual({ limit: 10, page: 2 });
    expect(list.input.safeParse({ page: 0 }).success).toBe(false);
  });

  it("names each database function after its tool", () => {
    for (const op of catalog) expect(op.rpc, op.name).toBe(op.toolName);
  });

  it("gives every argument a description an agent can read", () => {
    for (const op of catalog) {
      const schema = z.toJSONSchema(op.input) as {
        properties?: Record<string, { description?: string }>;
      };
      for (const [field, property] of Object.entries(schema.properties ?? {})) {
        expect(property.description, `${op.name}.${field}`).toBeTruthy();
      }
    }
  });

  it("answers the request the plan was written for", () => {
    const atRisk = catalog.find((op) => op.name === "points.at_risk");
    expect(atRisk?.examples).toContain("26-2 세미나 미수료 위험 명단");
    expect(atRisk?.input.parse({ season: "26-2", kind: "세미나" })).toEqual({
      season: "26-2",
      kind: "세미나",
    });
  });

  it("takes a set of members by names or by filters, as the database does", () => {
    const add = catalog.find((op) => op.name === "points.add")!;
    expect(Object.keys(add.input.shape).sort()).toEqual(
      [
        "members",
        "generation",
        "grade",
        "include_ob",
        "all",
        "points",
        "rule",
        "quantity",
        "title",
        "date",
        "dry_run",
      ].sort(),
    );
    expect(add.input.parse({ members: "이찬, 김용주", points: -1, title: "지각" })).toEqual({
      members: "이찬, 김용주",
      points: -1,
      title: "지각",
    });
    expect(add.input.parse({ members: ["이찬(7)"], points: 0.5, title: "t" })).toMatchObject({
      members: ["이찬(7)"],
    });
    expect(add.input.safeParse({ generation: 9, points: 0.3, title: "t" }).success).toBe(false);
    expect(add.input.safeParse({ generation: 9, points: 1 }).success).toBe(false);
    const remove = catalog.find((op) => op.name === "points.remove")!;
    expect(Object.keys(remove.input.shape).sort()).toEqual(
      ["event", "members", "generation", "grade", "include_ob", "all", "dry_run"].sort(),
    );
    const reset = catalog.find((op) => op.name === "points.reset")!;
    expect(reset.input.parse({ through: "26-2", dry_run: true })).toEqual({
      through: "26-2",
      dry_run: true,
    });
    // The season is never guessed.
    expect(reset.input.safeParse({}).success).toBe(false);
    const undo = catalog.find((op) => op.name === "history.undo")!;
    expect(Object.keys(undo.input.shape).sort()).toEqual(["batch", "dry_run"]);
  });

  it("clears an AIKUTHON's lists with an empty list", () => {
    const update = catalog.find((op) => op.name === "aikuthons.update")!;
    for (const key of ["tags", "tracks", "co_hosts", "supervisors", "sponsors"]) {
      expect(update.input.parse({ aikuthon: "13", [key]: [] })).toMatchObject({ [key]: [] });
    }
  });

  it("takes a schedule as rows or as a table of text", () => {
    const set = catalog.find((op) => op.name === "schedule.set")!;
    const base = { season: "27-1", kind: "세미나" };
    const rows = [{ number: 1, date: "2027-03-04", speakers: ["이찬", "김용주"] }];
    expect(set.input.parse({ ...base, rows })).toEqual({ ...base, rows });
    const text = "1회 2027-01-14 | CV: 이찬 | NLP: 박서연";
    expect(set.input.parse({ ...base, tracks: "CV, NLP", rows: text })).toMatchObject({
      rows: text,
    });
    // Presenters may be taken away, and the season is never guessed.
    expect(set.input.safeParse({ ...base, rows: [{ number: 1, speakers: [] }] }).success).toBe(
      true,
    );
    expect(set.input.safeParse({ kind: "세미나", rows: text }).success).toBe(false);
    expect(set.input.safeParse({ ...base, rows: [{ date: "2027-03-04" }] }).success).toBe(false);
  });

  it("takes files as upload items, with a path only once they are up", () => {
    const add = catalog.find((op) => op.name === "talks.files_add")!;
    const talk = "00000000-0000-4000-8000-0000000000b1";
    expect(
      add.input.parse({ talk, files: [{ name: "slides.pdf", bytes: 10 }], dry_run: true }),
    ).toEqual({ talk, files: [{ name: "slides.pdf", bytes: 10 }], dry_run: true });
    expect(add.input.safeParse({ talk, files: [{ name: "slides.pdf", bytes: 0 }] }).success).toBe(
      false,
    );
    expect(add.input.safeParse({ talk, files: [] }).success).toBe(false);
    const set = catalog.find((op) => op.name === "projects.files_set")!;
    expect(set.input.parse({ project: talk, presentation: null })).toEqual({
      project: talk,
      presentation: null,
    });
    for (const op of catalog) {
      for (const upload of op.uploads ?? []) {
        expect(Object.keys(op.input.shape), op.name).toContain(upload.arg);
      }
    }
  });
});
