import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { catalog } from "./index";
import { assertLocalDatabase, connectAgent, createPostgresRunner, readAgentEnv } from "./postgres";

describe("assertLocalDatabase", () => {
  it("accepts the local stack and refuses anything else", () => {
    expect(() =>
      assertLocalDatabase("postgresql://aiku_agent:x@127.0.0.1:54322/postgres"),
    ).not.toThrow();
    expect(() =>
      assertLocalDatabase(
        "postgresql://aiku_agent:x@aws-0-ap-northeast-2.pooler.supabase.com:5432/postgres",
      ),
    ).toThrow(/로컬/);
  });
});

describe("connectAgent", () => {
  const pooler =
    "postgresql://aiku_agent.x:y@aws-0-ap-northeast-2.pooler.supabase.com:6543/postgres";

  it("reaches another host only when asked to, as aiku.kr's server does", async () => {
    expect(() => connectAgent({ url: pooler })).toThrow(/로컬/);
    // postgres.js connects on the first query, so nothing is dialled here.
    const agent = connectAgent({ url: pooler, remote: true });
    await expect(agent.run("홍길동", catalog[0]!, {})).rejects.toMatchObject({
      code: "OPS_INVALID_ARGS",
    });
    await agent.close();
  });
});

describe("createPostgresRunner", () => {
  it("wants the actor as a member id", () => {
    expect(() =>
      createPostgresRunner({ url: "postgresql://a:b@127.0.0.1:1/x", actor: "홍길동" }),
    ).toThrow(/uuid/);
  });
});

describe("readAgentEnv", () => {
  it("finds .env.agent.local in a directory above", () => {
    const root = mkdtempSync(join(tmpdir(), "aiku-env-"));
    const deep = join(root, "tools", "aiku-mcp");
    mkdirSync(deep, { recursive: true });
    writeFileSync(
      join(root, ".env.agent.local"),
      "AIKU_AGENT_DB_URL=postgresql://aiku_agent:x@127.0.0.1:54322/postgres\nAIKU_ACTOR=abc\n",
    );
    const saved = { url: process.env.AIKU_AGENT_DB_URL, actor: process.env.AIKU_ACTOR };
    delete process.env.AIKU_AGENT_DB_URL;
    delete process.env.AIKU_ACTOR;
    try {
      expect(readAgentEnv(deep)).toEqual({
        url: "postgresql://aiku_agent:x@127.0.0.1:54322/postgres",
        actor: "abc",
      });
    } finally {
      if (saved.url !== undefined) process.env.AIKU_AGENT_DB_URL = saved.url;
      if (saved.actor !== undefined) process.env.AIKU_ACTOR = saved.actor;
    }
  });
});

// Against the local stack, when aiku-page's .env.agent.local and an actor are present.
const local = readAgentEnv(process.cwd());
describe.skipIf(!local.url || !local.actor)("against the local stack", () => {
  const op = (name: string) => catalog.find((entry) => entry.name === name)!;

  it("answers for the actor and refuses someone who is not an officer", async () => {
    const officer = createPostgresRunner({ url: local.url!, actor: local.actor! });
    const stranger = createPostgresRunner({
      url: local.url!,
      actor: "00000000-0000-4000-8000-000000000000",
    });
    try {
      expect(await officer(op("seasons.resolve"), { season: "2026-2" })).toMatchObject({
        name: "26-2",
        points_period: "26-여름 · 26-2",
      });
      await expect(stranger(op("seasons.resolve"), {})).rejects.toMatchObject({
        code: "OPS_FORBIDDEN",
      });
      const agent = connectAgent({ url: local.url! });
      try {
        expect(
          await agent.allowed("00000000-0000-4000-8000-000000000000", ["seasons:read"]),
        ).toEqual({ "seasons:read": false });
      } finally {
        await agent.close();
      }
    } finally {
      await officer.close();
      await stranger.close();
    }
  });

  it("answers a dry run with its plan and keeps nothing", async () => {
    const officer = createPostgresRunner({ url: local.url!, actor: local.actor! });
    try {
      const me = (await officer(op("members.get"), { member: local.actor! })) as {
        generation_number: number;
      };
      const args = { generation: me.generation_number, points: 0.5, title: "dry run test" };
      const plan = (await officer(op("points.add"), { ...args, dry_run: true })) as {
        dry_run: boolean;
        count: number;
        rows_changed: number;
        tables: string[];
      };
      expect(plan).toMatchObject({ dry_run: true, rows_changed: plan.count + 1 });
      expect(plan.tables.sort()).toEqual(["point_event_members", "point_events"]);
      const history = (await officer(op("history.list"), { limit: 5 })) as {
        batches: { summary: string | null }[];
      };
      expect(history.batches.map((batch) => batch.summary)).not.toContain(
        expect.stringContaining("dry run test"),
      );
    } finally {
      await officer.close();
    }
  });
});
