import { describe, expect, it } from "vitest";
import { z } from "zod";
import { catalog, POSITIONS, type Op } from "./index";

const WORD = /^[a-z0-9_-]+$/;
const HANGUL = /[\u3131-\u318e\uac00-\ud7a3]/;
const ID = "00000000-0000-4000-8000-0000000000b1";
/** What an update of either is told apart by; an add leaves it out unread. */
/** The paper or the news item an update is of; an addition has none. */
const idOf = (name: string) =>
  name === "news.update" ? { news: ID } : name === "publications.update" ? { publication: ID } : {};

/** Every key and every enum or const value in a JSON Schema. */
function schemaWords(node: unknown): string[] {
  if (Array.isArray(node)) return node.flatMap(schemaWords);
  if (typeof node !== "object" || node === null) return [];
  return Object.entries(node).flatMap(([key, value]) => {
    if (key === "properties") {
      return [
        ...Object.keys(value as object),
        ...Object.values(value as object).flatMap(schemaWords),
      ];
    }
    // "" is what clears a field, not a value anyone picks.
    if (key === "enum") return (value as unknown[]).filter((v) => v !== "").map(String);
    if (key === "const") return value === "" ? [] : [String(value)];
    return schemaWords(value);
  });
}

/** An example's arguments, read as the CLI reads them. */
function exampleArgs(op: Op, example: string): Record<string, unknown> {
  const words = [...example.matchAll(/"([^"]*)"|(\S+)/g)].map((m) => m[1] ?? m[2]!);
  expect(words.slice(0, op.command.length + 1), example).toEqual(["aiku", ...op.command]);
  const args: Record<string, unknown> = {};
  const rest = words.slice(op.command.length + 1);
  while (rest.length) {
    const flag = rest.shift()!;
    expect(flag, example).toMatch(/^--[a-z-]+$/);
    const key = flag.slice(2).replaceAll("-", "_");
    const values: string[] = [];
    while (rest.length && !rest[0]!.startsWith("--")) values.push(rest.shift()!);
    const upload = op.uploads?.find((one) => one.arg === key);
    if (upload) {
      const items = values.map((name) => ({ name, bytes: 1 }));
      args[key] = upload.many ? items : items[0];
      continue;
    }
    expect(values.length, `${example}: ${flag}`).toBeLessThan(2);
    const raw = values[0];
    const schema = (op.input.shape as Record<string, z.ZodType>)[key];
    expect(schema, `${example}: ${flag}`).toBeDefined();
    const typed = raw === undefined ? [true] : [raw, Number(raw), raw.split(/\s*,\s*/)];
    args[key] = typed.find((value) => schema!.safeParse(value).success) ?? raw;
  }
  return args;
}

describe("the words of a command", () => {
  it("are lowercase English: names, arguments and the values to pick from", () => {
    for (const op of catalog) {
      for (const word of [...op.command, op.toolName, ...schemaWords(z.toJSONSchema(op.input))]) {
        expect(word, op.name).toMatch(WORD);
      }
    }
  });

  it("have examples that run as they are, with Korean only in quoted text", () => {
    for (const op of catalog) {
      expect(op.examples?.length, op.name).toBeGreaterThan(0);
      for (const example of op.examples!) {
        const bare = example.replace(/"[^"]*"/g, '""');
        expect(bare, op.name).not.toMatch(HANGUL);
        expect(bare, op.name).not.toMatch(/[A-Z]/);
        const parsed = op.input.safeParse(exampleArgs(op, example.replace(/<[a-z]+-id>/g, ID)));
        expect(parsed.error?.issues, example).toBeUndefined();
      }
    }
  });

  it("take a standing value by its code only", () => {
    const input = (name: string) => catalog.find((op) => op.name === name)!.input;
    const mark = { session: ID, all: true };
    expect(input("attendance.set").safeParse({ ...mark, status: "excused_late" }).success).toBe(
      true,
    );
    expect(input("attendance.set").safeParse({ ...mark, status: "결석" }).success).toBe(false);
    expect(input("members.roster").safeParse({ grade: "senior" }).success).toBe(true);
    expect(input("members.roster").safeParse({ grade: "시니어" }).success).toBe(false);
    const seat = { member: "홍길동" };
    expect(input("positions.set").safeParse({ ...seat, title: "vice_president" }).success).toBe(
      true,
    );
    expect(input("positions.set").safeParse({ ...seat, title: "회장" }).success).toBe(false);
  });

  it("names a position by its code, with the generation after a colon", () => {
    expect(POSITIONS).toHaveLength(12);
    const input = (name: string) => catalog.find((op) => op.name === name)!.input;
    for (const name of ["positions.set", "positions.remove"]) {
      const reads = (title: string) => input(name).safeParse({ member: "홍길동", title }).success;
      for (const code of POSITIONS) expect(reads(code), `${name} ${code}`).toBe(true);
      for (const title of ["president:9", "president:0", "tech_lead:10"]) {
        expect(reads(title), `${name} ${title}`).toBe(true);
      }
      for (const title of [
        "next_president",
        "president:",
        "president:x",
        "president:1000",
        "president:9기",
        "head:9",
        "회장",
      ]) {
        expect(reads(title), `${name} ${title}`).toBe(false);
      }
      // One plain text with a description: the released command refuses whatever is not in
      // the first text branch of a union.
      const { properties } = z.toJSONSchema(input(name)) as { properties: Record<string, object> };
      expect(properties.title, name).toMatchObject({ type: "string" });
      for (const key of ["enum", "anyOf"]) expect(properties.title, name).not.toHaveProperty(key);
      for (const code of POSITIONS) {
        expect((properties.title as { description: string }).description).toContain(`${code}(`);
      }
    }
    // The title alone says whose it is; a generation is for taking away all of its positions.
    expect(Object.keys(input("positions.set").shape)).not.toContain("generation");
    const all = { member: "홍길동", generation: 9 };
    expect(input("positions.remove").parse(all)).toEqual(all);
  });

  it("gives four rights, asks for five, and has none for recruiting alone", () => {
    const accepts = (name: string, args: object) =>
      catalog.find((op) => op.name === name)!.input.safeParse(args).success;
    const given = ["external", "general", "tech", "presidency"];
    for (const level of given) {
      expect(accepts("access.set", { members: "홍길동", level }), level).toBe(true);
    }
    for (const level of [...given, "root"]) {
      expect(accepts("access.list", { level }), level).toBe(true);
    }
    expect(accepts("access.set", { members: "홍길동", level: "root" })).toBe(false);
    expect(accepts("access.set", { members: "홍길동", level: "recruiting" })).toBe(false);
    expect(accepts("access.list", { level: "recruiting" })).toBe(false);
  });
});

/** An operation's arguments by name, whichever operation it is. */
type Shape = Record<string, z.ZodType | undefined>;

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
    expect(high.map((op) => op.name).sort()).toEqual([
      "calendar.renew",
      "history.clear",
      "roots.transfer",
      "signups.reject",
    ]);
    const named: Record<string, string[]> = {
      "roots.transfer": ["member"],
      "signups.reject": ["request"],
    };
    for (const op of high) {
      expect(op.capability).toMatch(/:write$/);
      expect(Object.keys(op.input.shape)).toEqual([...(named[op.name] ?? []), "dry_run"]);
      expect(op.summary).toContain("되돌릴 수 없습니다");
      expect(op.summary).toContain("동의했을 때만");
    }
  });

  it("says which writes take stored things away or replace a whole list", () => {
    const destructive = catalog.filter((op) => op.destructive).map((op) => op.name);
    expect(destructive.sort()).toEqual([
      "aikuthons.awards_set",
      "aikuthons.organizers_set",
      "aikuthons.remove",
      "aikuthons.teams_set",
      "aikuthons.update",
      "attendance.clear",
      "attendance.take",
      "calendar.renew",
      "history.clear",
      "history.undo",
      "members.remove",
      "news.remove",
      "news.update",
      "points.remove",
      "points.reset",
      "positions.remove",
      "projects.files_set",
      "projects.remove",
      "projects.update",
      "publications.remove",
      "publications.update",
      "recruitments.remove",
      "roots.transfer",
      "schedule.meetings_set",
      "schedule.set",
      "sessions.remove",
      "signups.reject",
      "tags.merge",
      "tags.remove",
      "talks.files_remove",
      "talks.remove",
      "talks.update",
      "transition.active_ob_set",
      "transition.members_set",
      "transition.run",
      "transition.sessions_set",
    ]);
    // A name that says so is never left out, whatever is added later.
    for (const op of catalog.filter((one) => one.risk !== "read")) {
      if (/[._](remove|clear|reset|renew|reject|merge|undo)$/.test(op.name)) {
        expect(op.destructive, op.name).toBe(true);
      }
    }
  });

  it("chooses the founding generation, 0, as any other", () => {
    for (const op of catalog) {
      const field = (op.input.shape as Shape).generation;
      // A round recruits a generation after another: never the 0th.
      if (!field || op.name.startsWith("recruitments.")) continue;
      expect(field.safeParse(0).success, op.name).toBe(true);
      expect(field.safeParse(-1).success, op.name).toBe(false);
    }
  });

  it("clears a project's tags and people with an empty list, but takes no empty list of leads", () => {
    const shape = catalog.find((op) => op.name === "projects.update")!.input.shape as Shape;
    expect(shape.tags!.safeParse([]).success).toBe(true);
    expect(shape.members!.safeParse([]).success).toBe(true);
    expect(shape.leads!.safeParse([]).success).toBe(false);
  });

  it("clears a season's tracks with an empty list", () => {
    const shape = catalog.find((op) => op.name === "schedule.set")!.input.shape as Shape;
    expect(shape.tracks!.safeParse([]).success).toBe(true);
  });

  it("refuses an argument an operation does not have", () => {
    for (const op of catalog) {
      const result = op.input.safeParse({ dryRun: true });
      expect(result.success, op.name).toBe(false);
      expect(
        result.error!.issues.some((issue) => issue.code === "unrecognized_keys"),
        op.name,
      ).toBe(true);
    }
  });

  it("lets every member see to their own things, whom no argument can name", () => {
    const mine = catalog.filter((op) => op.capability.startsWith("me:"));
    expect(mine.map((op) => op.name)).toEqual([
      "todo.list",
      "calendar.link",
      "calendar.renew",
      "aikuthons.teams",
      "aikuthons.apply",
    ]);
    // A JUNIORTHON's are named by the contest; the member is always whoever is signed in.
    expect(mine.map((op) => Object.keys(op.input.shape))).toEqual([
      [],
      [],
      ["dry_run"],
      ["aikuthon"],
      ["aikuthon", "school_year", "major", "study", "contests", "withdraw", "dry_run"],
    ]);
    // It makes no batch, so it says itself that nothing takes it back.
    expect(mine[2]!.summary).toContain("되돌릴 수 없습니다");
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
    expect(atRisk?.requests).toContain("26-2 세미나 미수료 위험 명단");
    expect(atRisk?.input.parse({ season: "26-2", kind: "seminar" })).toEqual({
      season: "26-2",
      kind: "seminar",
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
    expect(add.input.parse({ members: "홍길동, 김철수", points: -1, title: "지각" })).toEqual({
      members: "홍길동, 김철수",
      points: -1,
      title: "지각",
    });
    expect(add.input.parse({ members: ["홍길동(7)"], points: 0.5, title: "t" })).toMatchObject({
      members: ["홍길동(7)"],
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

  it("keeps papers apart from awards and notices", () => {
    const names = (area: string) =>
      catalog.filter((op) => op.name.startsWith(`${area}.`)).map((op) => op.name);
    expect(names("publications")).toEqual([
      "publications.list",
      "publications.stats",
      "publications.add",
      "publications.update",
      "publications.remove",
    ]);
    expect(names("news")).toEqual(["news.list", "news.add", "news.update", "news.remove"]);
    const op = (name: string) => catalog.find((one) => one.name === name)!;
    for (const name of [...names("publications"), ...names("news")]) {
      expect(op(name).capability, name).toBe(
        `${name.split(".")[0]}:${op(name).risk === "read" ? "read" : "write"}`,
      );
    }
    // What only a paper has, and what only the other news has.
    const has = (name: string) => Object.keys(op(name).input.shape);
    const ofPapers = [
      "author_positions",
      "arxiv_url",
      "huggingface_url",
      "github_url",
      "project_url",
    ];
    for (const action of ["add", "update"]) {
      expect(has(`publications.${action}`)).toEqual(expect.arrayContaining(ofPapers));
      for (const key of ["kind", "link_label", "guests"]) {
        expect(has(`publications.${action}`), key).not.toContain(key);
      }
      for (const key of [...ofPapers, "guests"]) {
        expect(has(`news.${action}`), key).not.toContain(key);
      }
    }
    for (const kind of ["paper", "수상"]) {
      expect(op("news.add").input.safeParse({ title: "t", kind }).success, kind).toBe(false);
      expect(op("news.list").input.safeParse({ kind }).success, kind).toBe(false);
    }
    // Which kind it is, is the database's to fill in (notice).
    expect(op("news.add").input.parse({ title: "t" })).toEqual({ title: "t" });
  });

  it("clears the venue and members of a paper or a news item with empty values", () => {
    for (const [name, id] of [
      ["news.update", "news"],
      ["publications.update", "publication"],
    ] as const) {
      const cleared = { [id]: ID, venue: "", members: [] };
      expect(catalog.find((op) => op.name === name)!.input.parse(cleared), name).toEqual(cleared);
    }
  });

  it("lists and counts by venue and member, asked for alike", () => {
    for (const name of ["news.list", "publications.list", "publications.stats"]) {
      const { input } = catalog.find((op) => op.name === name)!;
      for (const venues of ["CVPR, ICCV", ["CVPR 2026", "ICCV"]]) {
        const asked = { venues, member: "홍길동(7)" };
        expect(input.parse(asked), name).toEqual(asked);
      }
      expect(input.parse({}), name).toEqual({});
      expect(input.safeParse({ venues: [] }).success, name).toBe(false);
      // Counts are never cut short.
      expect(Object.keys(input.shape).includes("limit"), name).toBe(name.endsWith(".list"));
    }
  });

  it("counts everyone on a paper or a team, members or not", () => {
    for (const name of ["news.add", "news.update", "publications.add", "publications.update"]) {
      const { input } = catalog.find((op) => op.name === name)!;
      const read = (people_count: unknown) =>
        input.safeParse({ ...idOf(name), title: "t", people_count });
      // 0 clears it; fewer than the members listed is the database's to refuse.
      for (const count of [0, 1, 5, 1000]) {
        expect(read(count).data, `${name} ${count}`).toMatchObject({ people_count: count });
      }
      for (const count of [-1, 1.5, 1001, "5", null]) {
        expect(read(count).success, `${name} ${count}`).toBe(false);
      }
      expect(read(undefined).success, name).toBe(true);
    }
  });

  it("takes which author of a paper each member is, * for equal contribution", () => {
    for (const name of ["publications.add", "publications.update"]) {
      const { input } = catalog.find((op) => op.name === name)!;
      const read = (author_positions: unknown) =>
        input.safeParse({
          ...idOf(name),
          title: "t",
          members: ["홍길동", "김철수"],
          author_positions,
        });
      // "0" is a place not known; an MCP client may send plain integers. How many there
      // are, and which may repeat, is the database's to check.
      for (const places of [
        ["1*", "3"],
        ["1*", "1*"],
        ["2*", "0"],
        ["12"],
        [1, 3],
        ["1*", 3],
        [],
      ]) {
        expect(read(places).data, `${name} ${places}`).toMatchObject({ author_positions: places });
      }
      for (const places of [
        ["0*"],
        ["*"],
        ["1**"],
        ["-1"],
        ["1저자"],
        [""],
        [-1],
        [1.5],
        "1*, 3",
        1,
      ]) {
        expect(read(places).success, `${name} ${places}`).toBe(false);
      }
    }
  });

  it("links a paper to its arXiv, Hugging Face, GitHub and project pages", () => {
    const links = ["arxiv_url", "huggingface_url", "github_url", "project_url"];
    for (const name of ["publications.add", "publications.update"]) {
      const { input } = catalog.find((op) => op.name === name)!;
      for (const key of links) {
        const read = (address: unknown) =>
          input.safeParse({ ...idOf(name), title: "t", [key]: address });
        // "" clears it; the right site for each is the database's to check.
        for (const address of ["https://example.com/a", "http://example.com", ""]) {
          expect(read(address).data, `${name} ${key}`).toMatchObject({ [key]: address });
        }
        for (const address of ["example.com/a", "/news", "javascript:alert(1)", "https://a b", 1]) {
          expect(read(address).success, `${name} ${key} ${address}`).toBe(false);
        }
      }
    }
  });

  it("takes the date of a paper or a news item as a year, a month or a day", () => {
    for (const name of ["news.add", "news.update", "publications.add", "publications.update"]) {
      const { input } = catalog.find((op) => op.name === name)!;
      const read = (published_on: unknown) =>
        input.safeParse({ ...idOf(name), title: "t", published_on });
      for (const value of ["2024", "2024-10", "2024-10-19", "2024-02-29", ""]) {
        expect(read(value).data, `${name} ${value}`).toMatchObject({ published_on: value });
      }
      for (const value of [
        "24",
        "2024-1",
        "2024-00",
        "2024-13",
        "2024-10-00",
        "2024-10-32",
        "2024-13-01",
        "2023-02-29",
        "2024-04-31",
        "2024.10",
        "2024-10-19 ",
        2024,
      ]) {
        expect(read(value).success, `${name} ${value}`).toBe(false);
      }
      expect(read("2024-04-31").error?.issues.map((issue) => issue.message)).toEqual([
        "존재하지 않는 날짜입니다.",
      ]);
      expect(read("2024-13-01").error?.issues).toHaveLength(1);
      // Plain text in the JSON Schema too, which the CLI and the MCP server read.
      const schema = z.toJSONSchema(input, { io: "input" }) as {
        properties: Record<string, object>;
      };
      expect(schema.properties.published_on, name).toMatchObject({ type: "string" });
    }
    // A day that others need whole stays whole.
    const { input } = catalog.find((op) => op.name === "recruitments.update")!;
    expect(input.safeParse({ generation: 10, recruiting_close_day: "2027" }).success).toBe(false);
    expect(input.safeParse({ generation: 10, announced_from: "2027-03" }).success).toBe(false);
  });

  it("lists the official days, each by its one name", () => {
    const days = catalog.find((op) => op.name === "days.list")!;
    expect(days).toMatchObject({ risk: "read", capability: "recruiting:read", rpc: "days_list" });
    expect(days.input.parse({})).toEqual({});
    expect(days.input.parse({ generation: 10 })).toEqual({ generation: 10 });
    for (const code of [
      "recruiting_start_day",
      "recruiting_close_day",
      "recruiting_final_day",
      "ot_day",
      "shared_rights_day",
      "handover_day",
      "season_start_day",
    ]) {
      expect(days.summary).toContain(`${code}(`);
    }
  });

  it("enters the days of a round by those names, and never the days that follow from them", () => {
    const round = {
      generation: 10,
      recruiting_start_day: "2027-03-02",
      recruiting_close_day: "2027-03-09",
    };
    const added = { ...round, apply_url: "https://forms.gle/example" };
    const { input: add } = catalog.find((op) => op.name === "recruitments.add")!;
    const { input: update } = catalog.find((op) => op.name === "recruitments.update")!;
    // The final day may come later, and "" takes it back.
    expect(add.parse(added)).toEqual(added);
    for (const recruiting_final_day of ["2027-03-16", ""]) {
      expect(add.safeParse({ ...added, recruiting_final_day }).success).toBe(true);
      expect(update.safeParse({ generation: 10, recruiting_final_day }).success).toBe(true);
    }
    const { recruiting_close_day: _, ...unclosed } = added;
    expect(add.safeParse(unclosed).success).toBe(false);
    for (const key of [
      "opens_on",
      "closes_on",
      "results_on",
      "shared_rights_day",
      "handover_day",
    ]) {
      for (const [input, args] of [
        [add, added],
        [update, round],
      ] as const) {
        expect(input.safeParse({ ...args, [key]: "2027-03-02" }).error?.issues, key).toMatchObject([
          { code: "unrecognized_keys", keys: [key] },
        ]);
      }
    }
    // The handover has no command of its own.
    expect(catalog.map((op) => op.name)).not.toContain("generations.handover");
  });

  it("takes a schedule as rows or as a table of text", () => {
    const set = catalog.find((op) => op.name === "schedule.set")!;
    const base = { season: "27-1", kind: "seminar" };
    const rows = [{ number: 1, date: "2027-03-04", speakers: ["홍길동", "김철수"] }];
    expect(set.input.parse({ ...base, rows })).toEqual({ ...base, rows });
    const text = "1 2027-01-14 | cv: 홍길동 | nlp: 이영희";
    expect(set.input.parse({ ...base, tracks: "cv, nlp", rows: text })).toMatchObject({
      rows: text,
    });
    // Presenters may be taken away, and the season is never guessed.
    expect(set.input.safeParse({ ...base, rows: [{ number: 1, speakers: [] }] }).success).toBe(
      true,
    );
    expect(set.input.safeParse({ kind: "seminar", rows: text }).success).toBe(false);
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
