import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { parseEnv } from "node:util";
import postgres from "postgres";
import type { Op } from "./define-op";
import { dryRunResult, OpError, toOpError } from "./errors";

/** Runs one operation for one actor and returns the database's answer. */
export type Runner = ((op: Op, args: Record<string, unknown>) => Promise<unknown>) & {
  close(): Promise<void>;
};

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const LOCAL_HOSTS = new Set(["127.0.0.1", "localhost", "::1", "[::1]"]);

/**
 * The aiku command and a local aiku-mcp reach the local Supabase stack only. A URL
 * for any other host is refused here; production is reached through aiku.kr's
 * gateway, which connects with `connectAgent({ remote: true })`.
 */
export function assertLocalDatabase(url: string): void {
  if (!isLocalDatabase(url)) {
    throw new OpError(
      "OPS_FORBIDDEN",
      "로컬 Supabase 스택에만 연결할 수 있습니다. 운영 데이터베이스는 aiku.kr 로그인을 통해 접근합니다.",
    );
  }
}

function isLocalDatabase(url: string): boolean {
  let host: string;
  try {
    host = new URL(url).hostname;
  } catch {
    throw new OpError("OPS_UNAVAILABLE", "AIKU_AGENT_DB_URL을 읽지 못했습니다.");
  }
  return LOCAL_HOSTS.has(host);
}

/** One connection pool as aiku_agent, which runs operations for any actor. */
export type AgentConnection = {
  /** Runs one operation for the actor (a member id) and returns the database's answer. */
  run(actor: string, op: Op, args: Record<string, unknown>): Promise<unknown>;
  /**
   * Whether the actor may do each capability now, as the database's ops.actor_can
   * decides ("members:read" → true). The rule lives only in the database.
   */
  allowed(actor: string, capabilities: readonly string[]): Promise<Record<string, boolean>>;
  close(): Promise<void>;
};

const checkActor = (actor: string) => {
  if (!UUID.test(actor)) {
    throw new OpError("OPS_INVALID_ARGS", "실행 주체(actor)는 회원 id(uuid)여야 합니다.");
  }
};

/**
 * Connects as aiku_agent. Operations run as `ops.<rpc>(actor, args)`: the arguments
 * are checked against the operation's schema first, and the database checks the
 * actor's permission again.
 *
 * Without `remote` only the local stack is accepted. With it (aiku.kr's server, on
 * Vercel) any host is, over TLS: Supabase's pooler in transaction mode, which is
 * why statements are not prepared. The pool is small; a serverless instance keeps
 * it between requests.
 */
export function connectAgent({
  url,
  remote = false,
  max = 1,
}: {
  url: string;
  remote?: boolean;
  max?: number;
}): AgentConnection {
  const local = isLocalDatabase(url);
  if (!remote && !local) assertLocalDatabase(url);
  const sql = postgres(url, {
    max,
    prepare: false,
    idle_timeout: 30,
    connect_timeout: 10,
    // Supabase's pooler presents its own certificate authority: encrypted, not pinned.
    ssl: local ? false : "require",
    onnotice: () => {},
    connection: { application_name: "aiku-agent" },
  });
  return {
    async run(actor, op, args) {
      try {
        checkActor(actor);
        const input = op.input.parse(args);
        // The arguments travel as text and become jsonb in the database, so postgres.js
        // does not encode them a second time.
        const rows = await sql.unsafe(`select ops.${op.rpc}($1::uuid, $2::text::jsonb) as result`, [
          actor,
          JSON.stringify(input),
        ]);
        return rows[0]?.result ?? null;
      } catch (error) {
        // A dry run raises its plan so that nothing is kept: that is the answer.
        const preview = dryRunResult(error);
        if (preview !== undefined) return preview;
        throw toOpError(error);
      }
    },
    async allowed(actor, capabilities) {
      try {
        checkActor(actor);
        const rows = await sql.unsafe(
          "select ops.actor_allowed($1::uuid, $2::text::jsonb) as result",
          [actor, JSON.stringify({ capabilities: [...new Set(capabilities)] })],
        );
        return (rows[0]?.result ?? {}) as Record<string, boolean>;
      } catch (error) {
        throw toOpError(error);
      }
    },
    close: () => sql.end({ timeout: 5 }),
  };
}

/**
 * A runner bound to one actor, on the local stack: what the aiku command uses
 * until it signs in through aiku.kr.
 */
export function createPostgresRunner({ url, actor }: { url: string; actor: string }): Runner {
  assertLocalDatabase(url);
  checkActor(actor);
  const agent = connectAgent({ url });
  const run = (op: Op, args: Record<string, unknown>) => agent.run(actor, op, args);
  return Object.assign(run, { close: () => agent.close() });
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
