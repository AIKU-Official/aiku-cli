import { z } from "zod";

/**
 * How an operation may change the database.
 * - read: never writes.
 * - low: a write the agent may apply after showing its plan in the conversation; it is one
 *   batch that history.undo takes back.
 * - high: a write that nothing can take back. It answers no batch, and the clients say so
 *   before asking for a yes.
 */
export type OpRisk = "read" | "low" | "high";

/**
 * An argument that carries files to upload: its values are upload items
 * ({ name, bytes, path? }). A dry run answers with a signed URL for each file,
 * the client PUTs the files there, and the same call with each item's `path`
 * keeps them (see aiku-page's 20261222000070_ops_file_uploads.sql).
 */
export type OpUpload = {
  /** The argument holding the upload items. */
  arg: string;
  /** A list of items; else a single item, or null to clear. */
  many: boolean;
  /** What files it takes: "pdf" (slides) or "image" (gif, jpeg, jpg, png, webp). */
  kind: "pdf" | "image";
};

/** One operation: the only kind of thing an agent can do to the AIKU database. */
export type OpDefinition<Input extends z.ZodObject = z.ZodObject> = {
  /**
   * "area.action", e.g. "attendance.set", which the CLI shows as `aiku attendance set`;
   * or "area.sub.action", e.g. "points.entries.add", as `aiku points entries add`.
   */
  name: string;
  /** One line, in Korean, saying what the operation does. Shown as the tool's description. */
  summary: string;
  /** What the actor must be allowed to do, "attendance:write". The database checks it again. */
  capability: string;
  risk: OpRisk;
  /**
   * The write takes stored things away or replaces a whole list of them, though it can
   * be undone: a removal, a reset, a merge, a sheet saved anew. The MCP server marks such
   * a tool destructive, so that a client may ask the person first. What cannot be undone
   * (risk "high") always is, and need not say so.
   */
  destructive?: boolean;
  /**
   * The arguments, checked before anything reaches the database. An argument that is not
   * among them is refused (defineOp makes the object strict), at the top level only: an
   * upload item or a row of a schedule may carry back what an answer gave with it.
   */
  input: Input;
  /** The function in the database's ops schema that runs it: ops.<rpc>(actor, args). */
  rpc: string;
  /**
   * Command lines that run it, `aiku attendance set …`, as the CLI's help shows them.
   * Everything but quoted text a person types (a name, a title) is lowercase English.
   */
  examples?: readonly string[];
  /** Requests in plain language this operation answers, to help an agent pick it. */
  requests?: readonly string[];
  /** The arguments that carry files, when it takes any. */
  uploads?: readonly OpUpload[];
};

export type Op<Input extends z.ZodObject = z.ZodObject> = Readonly<
  OpDefinition<Input> & {
    destructive: boolean;
    /** The MCP tool name: the words joined by "_", "attendance_set". */
    toolName: string;
    /** The CLI words, two or three, with "_" written as "-": ["attendance", "set"]. */
    command: OpCommand;
  }
>;

/** The CLI words of an operation: `aiku <area> <action>` or `aiku <area> <sub> <action>`. */
export type OpCommand = readonly [string, string] | readonly [string, string, string];

const NAME = /^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*){1,2}$/;
const RPC = /^[a-z][a-z0-9_]*$/;
const CAPABILITY = /^[a-z][a-z0-9_]*:(read|write)$/;

/** Checks an operation's definition and adds the names the CLI and MCP use for it. */
export function defineOp<Input extends z.ZodObject>(definition: OpDefinition<Input>): Op<Input> {
  if (!NAME.test(definition.name)) {
    throw new Error(
      `Operation name "${definition.name}" must look like "area.action" or "area.sub.action".`,
    );
  }
  if (!RPC.test(definition.rpc)) {
    throw new Error(
      `Operation ${definition.name}: rpc "${definition.rpc}" is not a function name.`,
    );
  }
  if (!CAPABILITY.test(definition.capability)) {
    throw new Error(
      `Operation ${definition.name}: capability "${definition.capability}" must look like "area:read" or "area:write".`,
    );
  }
  if (definition.risk === "read" && !definition.capability.endsWith(":read")) {
    throw new Error(`Operation ${definition.name} reads, so its capability must end in ":read".`);
  }
  if (definition.risk === "read" && definition.destructive) {
    throw new Error(`Operation ${definition.name} reads, so it cannot be destructive.`);
  }
  if (definition.risk === "high" && definition.destructive === false) {
    throw new Error(`Operation ${definition.name} is of high risk, so it is destructive.`);
  }
  if (!definition.summary.trim()) {
    throw new Error(`Operation ${definition.name} needs a summary.`);
  }
  for (const upload of definition.uploads ?? []) {
    if (!Object.hasOwn(definition.input.shape, upload.arg)) {
      throw new Error(
        `Operation ${definition.name}: upload argument "${upload.arg}" is not in its input.`,
      );
    }
    if (definition.risk === "read") {
      throw new Error(`Operation ${definition.name} reads, so it cannot take uploads.`);
    }
  }
  const words = definition.name.split(".");
  return Object.freeze({
    ...definition,
    // Dropped in silence, a mistyped `dry_run` would keep the write and a mistyped filter
    // would widen it.
    input: definition.input.strict() as unknown as Input,
    destructive: definition.destructive ?? definition.risk === "high",
    toolName: words.join("_"),
    command: Object.freeze(words.map((word) => word.replaceAll("_", "-"))) as unknown as OpCommand,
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
