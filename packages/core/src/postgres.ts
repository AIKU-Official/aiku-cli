import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { parseEnv } from "node:util";
import postgres from "postgres";
import type { Op } from "./define-op";
import { OpError, toOpError } from "./errors";

/** Runs one operation for one actor and returns the database's answer. */
export type Runner = ((op: Op, args: Record<string, unknown>) => Promise<unknown>) & {
  close(): Promise<void>;
};

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const LOCAL_HOSTS = new Set(["127.0.0.1", "localhost", "::1", "[::1]"]);

/**
 * Until sign-in exists (aiku-mcp at mcp.aiku.kr), agents run against the local
 * Supabase stack only. A URL for any other host is refused here.
 */
export function assertLocalDatabase(url: string): void {
  let host: string;
  try {
    host = new URL(url).hostname;
  } catch {
    throw new OpError("OPS_UNAVAILABLE", "AIKU_AGENT_DB_URL을 읽지 못했습니다.");
  }
  if (!LOCAL_HOSTS.has(host)) {
    throw new OpError(
      "OPS_FORBIDDEN",
      "지금은 로컬 Supabase 스택에만 연결합니다. 운영 데이터베이스는 로그인이 붙은 뒤 mcp.aiku.kr로 씁니다.",
    );
  }
}

/**
 * Connects as aiku_agent and runs operations as `ops.<rpc>(actor, args)`. The
 * arguments are checked against the operation's schema first; the database checks
 * the actor's permission again.
 */
export function createPostgresRunner({ url, actor }: { url: string; actor: string }): Runner {
  assertLocalDatabase(url);
  if (!UUID.test(actor)) {
    throw new OpError("OPS_INVALID_ARGS", "실행하는 사람(actor)은 회원 id(uuid)로 주세요.");
  }
  const sql = postgres(url, {
    max: 1,
    prepare: false,
    idle_timeout: 30,
    connect_timeout: 10,
    onnotice: () => {},
    connection: { application_name: "aiku-agent" },
  });
  const run = async (op: Op, args: Record<string, unknown>) => {
    try {
      const input = op.input.parse(args);
      // The arguments travel as text and become jsonb in the database, so postgres.js
      // does not encode them a second time.
      const rows = await sql.unsafe(`select ops.${op.rpc}($1::uuid, $2::text::jsonb) as result`, [
        actor,
        JSON.stringify(input),
      ]);
      return rows[0]?.result ?? null;
    } catch (error) {
      throw toOpError(error);
    }
  };
  return Object.assign(run, { close: () => sql.end({ timeout: 5 }) });
}

/**
 * AIKU_AGENT_DB_URL and AIKU_ACTOR, from the environment or else from the nearest
 * .env.agent.local above any of the given directories (aiku-page's root, where
 * `pnpm db:agent:local` writes it).
 */
export function readAgentEnv(...from: string[]): { url?: string; actor?: string } {
  let file: Record<string, string> = {};
  outer: for (const start of from) {
    for (let dir = start; ; dir = dirname(dir)) {
      try {
        file = parseEnv(readFileSync(join(dir, ".env.agent.local"), "utf8")) as Record<
          string,
          string
        >;
        break outer;
      } catch {
        if (dirname(dir) === dir) break;
      }
    }
  }
  return {
    url: process.env.AIKU_AGENT_DB_URL ?? file.AIKU_AGENT_DB_URL,
    actor: process.env.AIKU_ACTOR ?? file.AIKU_ACTOR,
  };
}
