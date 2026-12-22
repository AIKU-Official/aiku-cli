import { describe, expect, it } from "vitest";

import { catalog, OpError, type Op } from "@aiku/core";
import type { Runner } from "@aiku/core/postgres";

import { connectAgent, createProgram } from "./program";

function harness(answer: (op: Op, args: Record<string, unknown>) => unknown) {
  const calls: Array<{ op: string; args: Record<string, unknown>; connection: unknown }> = [];
  const out: string[] = [];
  const err: string[] = [];
  const program = createProgram({
    connect: (connection) =>
      Object.assign(
        async (op: Op, args: Record<string, unknown>) => {
          calls.push({ op: op.name, args, connection });
          return answer(op, args);
        },
        { close: async () => {} },
      ) as Runner,
    write: { out: (text) => out.push(text), err: (text) => err.push(text) },
  }).exitOverride();
  return { program, calls, out, err };
}

describe("aiku", () => {
  it("prints its version", async () => {
    const program = createProgram().exitOverride();
    let printed = "";
    program.configureOutput({ writeOut: (text) => (printed += text) });
    await expect(program.parseAsync(["node", "aiku", "--version"])).rejects.toThrow();
    expect(printed).toMatch(/^aiku \d+\.\d+\.\d+ \(core \d+\.\d+\.\d+\)\n$/);
  });

  it("has one command per catalog operation", () => {
    const program = createProgram();
    const commands = program.commands.flatMap((area) =>
      area.commands.map((action) => `${area.name()} ${action.name()}`),
    );
    expect(commands.sort()).toEqual(catalog.map((op) => op.command.join(" ")).sort());
  });

  it("turns flags into the operation's arguments", async () => {
    const { program, calls, out } = harness(() => ({ members: [] }));
    await program.parseAsync([
      "node",
      "aiku",
      "--local",
      "--as",
      "00000000-0000-4000-8000-000000000001",
      "points",
      "at-risk",
      "--season",
      "26-2",
      "--kind",
      "seminar",
      "--within",
      "2",
      "--json",
    ]);
    expect(calls).toEqual([
      {
        op: "points.at_risk",
        args: { season: "26-2", kind: "seminar", within: 2 },
        connection: expect.objectContaining({
          local: true,
          as: "00000000-0000-4000-8000-000000000001",
        }),
      },
    ]);
    expect(out).toEqual(['{"members":[]}']);
  });

  it("passes boolean flags as true", async () => {
    const { program, calls } = harness(() => null);
    await program.parseAsync(["node", "aiku", "--local", "members", "roster", "--include-ob"]);
    expect(calls[0]?.args).toEqual({ include_ob: true });
  });

  it("prints a refusal with its code and fails", async () => {
    const { program, err } = harness(() => {
      throw new OpError("OPS_AMBIGUOUS", "이름이 같은 회원이 두 명입니다.");
    });
    await program.parseAsync(["node", "aiku", "--local", "members", "get", "--member", "홍길동"]);
    expect(err).toEqual(["OPS_AMBIGUOUS: 이름이 같은 회원이 두 명입니다."]);
    expect(process.exitCode).toBe(1);
    process.exitCode = 0;
  });
});

describe("connectAgent", () => {
  it("does not reach production before sign-in exists", () => {
    expect(() => connectAgent({})).toThrow(/--local/);
  });
});
