import { z } from "zod";
import type { Op, OpCommand, OpRisk, OpUpload } from "./define-op";

/** A JSON Schema (draft 2020-12) object, as z.toJSONSchema writes it. */
export type JsonSchema = Record<string, unknown>;

/**
 * One operation as JSON: what aiku.kr's GET /api/ops lists for the CLI and the MCP
 * server, which build their commands and tools from it. The rpc stays out: clients
 * name an operation, the gateway picks the database function.
 */
export type OpDescription = {
  name: string;
  toolName: string;
  command: OpCommand;
  summary: string;
  capability: string;
  risk: OpRisk;
  /** It takes stored things away or replaces a whole list of them. */
  destructive: boolean;
  /** Command lines, for the CLI's help. */
  examples: readonly string[];
  /** Requests in plain language, for an agent choosing a tool. */
  requests: readonly string[];
  /** The arguments, from the operation's zod schema. */
  input: JsonSchema;
  /** The arguments that carry files to upload; absent when it takes none. */
  uploads?: readonly OpUpload[];
};

/** An operation as JSON, with the JSON Schema of its arguments. */
export function describeOp(op: Op): OpDescription {
  return {
    name: op.name,
    toolName: op.toolName,
    command: op.command,
    summary: op.summary,
    capability: op.capability,
    risk: op.risk,
    destructive: op.destructive,
    examples: op.examples ?? [],
    requests: op.requests ?? [],
    // "input": what a caller may send, so fields with defaults stay optional.
    input: z.toJSONSchema(op.input, { target: "draft-2020-12", io: "input" }) as JsonSchema,
    ...(op.uploads?.length ? { uploads: op.uploads.map((upload) => ({ ...upload })) } : {}),
  };
}

/** Every operation of a catalog as JSON, in the catalog's order. */
export function describeCatalog(ops: readonly Op[]): OpDescription[] {
  return ops.map(describeOp);
}
