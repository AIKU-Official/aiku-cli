import { z } from "zod";

/**
 * How an operation may change the database.
 * - read: never writes.
 * - low: a write the agent may apply after showing its plan in the conversation.
 * - high: a write that only applies once the officer confirms it on aiku.kr.
 */
export type OpRisk = "read" | "low" | "high";

/** One operation: the only kind of thing an agent can do to the AIKU database. */
export type OpDefinition<Input extends z.ZodObject = z.ZodObject> = {
  /** "area.action", e.g. "attendance.set". The CLI shows it as `aiku attendance set`. */
  name: string;
  /** One line, in Korean, saying what the operation does. Shown as the tool's description. */
  summary: string;
  /** What the actor must be allowed to do, "attendance:write". The database checks it again. */
  capability: string;
  risk: OpRisk;
  /** The arguments, checked before anything reaches the database. */
  input: Input;
  /** The function in the database's ops schema that runs it: ops.<rpc>(actor, args). */
  rpc: string;
  /** Requests in plain language this operation answers, to help an agent pick it. */
  examples?: readonly string[];
};

export type Op<Input extends z.ZodObject = z.ZodObject> = Readonly<
  OpDefinition<Input> & {
    /** The MCP tool name, "attendance_set". */
    toolName: string;
    /** The CLI words, ["attendance", "set"]. */
    command: readonly [string, string];
  }
>;

const NAME = /^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$/;
const RPC = /^[a-z][a-z0-9_]*$/;
const CAPABILITY = /^[a-z][a-z0-9_]*:(read|write|decide|assign|revert)$/;

/** Checks an operation's definition and adds the names the CLI and MCP use for it. */
export function defineOp<Input extends z.ZodObject>(definition: OpDefinition<Input>): Op<Input> {
  if (!NAME.test(definition.name)) {
    throw new Error(`Operation name "${definition.name}" must look like "area.action".`);
  }
  if (!RPC.test(definition.rpc)) {
    throw new Error(
      `Operation ${definition.name}: rpc "${definition.rpc}" is not a function name.`,
    );
  }
  if (!CAPABILITY.test(definition.capability)) {
    throw new Error(
      `Operation ${definition.name}: capability "${definition.capability}" must look like "area:read".`,
    );
  }
  if (definition.risk === "read" && !definition.capability.endsWith(":read")) {
    throw new Error(`Operation ${definition.name} reads, so its capability must end in ":read".`);
  }
  if (!definition.summary.trim()) {
    throw new Error(`Operation ${definition.name} needs a summary.`);
  }
  const [area, action] = definition.name.split(".") as [string, string];
  return Object.freeze({
    ...definition,
    toolName: `${area}_${action}`,
    command: [area, action.replaceAll("_", "-")] as const,
  });
}

/** Checks that no two operations share a name, a tool name or a CLI command. */
export function defineCatalog<const Ops extends readonly Op[]>(ops: Ops): Ops {
  const seen = new Set<string>();
  for (const op of ops) {
    for (const key of [op.name, op.toolName, op.command.join(" ")]) {
      if (seen.has(key)) throw new Error(`Two operations are both called "${key}".`);
      seen.add(key);
    }
  }
  return Object.freeze([...ops]) as unknown as Ops;
}
