import { Command, Option } from "commander";
import { z } from "zod";

import { catalog, CORE_VERSION, OpError, toOpError, type Op } from "@aiku/core";
import { createPostgresRunner, readAgentEnv, type Runner } from "@aiku/core/postgres";

import packageJson from "../package.json" with { type: "json" };

type GlobalOptions = { local?: boolean; as?: string; json?: boolean };

export type ProgramOptions = {
  /** Opens the connection an operation runs on. Tests pass a fake. */
  connect?: (options: GlobalOptions) => Runner;
  /** Where answers and errors go. */
  write?: { out: (text: string) => void; err: (text: string) => void };
};

/** Without --local there is nothing to connect to yet: production comes with sign-in. */
export function connectAgent({ local, as }: GlobalOptions): Runner {
  if (!local) {
    throw new OpError(
      "OPS_UNAVAILABLE",
      "운영 데이터베이스 연결을 지원하지 않습니다. 로컬 Supabase 스택은 --local로 연결합니다.",
    );
  }
  const env = readAgentEnv(process.cwd());
  if (!env.url) {
    throw new OpError(
      "OPS_UNAVAILABLE",
      "AIKU_AGENT_DB_URL이 없습니다. aiku-page에서 pnpm db:agent:local을 실행하세요.",
    );
  }
  const actor = as ?? env.actor;
  if (!actor) {
    throw new OpError(
      "OPS_INVALID_ARGS",
      "실행 주체를 --as <member-id> 또는 AIKU_ACTOR로 지정해야 합니다.",
    );
  }
  return createPostgresRunner({ url: env.url, actor });
}

type Field = {
  key: string;
  kind: "string" | "number" | "boolean";
  required: boolean;
  text: string;
};

/** The command-line shape of one argument, read from the operation's schema. */
function fieldOf(key: string, schema: z.ZodType): Field {
  let inner = schema;
  let required = true;
  if (inner instanceof z.ZodOptional) {
    required = false;
    inner = inner.unwrap() as z.ZodType;
  }
  const kind =
    inner instanceof z.ZodNumber ? "number" : inner instanceof z.ZodBoolean ? "boolean" : "string";
  const text = schema.description ?? inner.description ?? "";
  return { key, kind, required, text: required ? `${text} (필수)` : text };
}

const flag = (key: string) => `--${key.replaceAll("_", "-")}`;

function addOperation(parent: Command, op: Op, options: Required<ProgramOptions>): void {
  const command = parent.command(op.command[1]).description(op.summary);
  const fields = Object.entries(op.input.shape).map(([key, schema]) =>
    fieldOf(key, schema as z.ZodType),
  );
  const attributes = new Map<string, string>();
  for (const field of fields) {
    const option =
      field.kind === "boolean"
        ? new Option(flag(field.key), field.text)
        : new Option(`${flag(field.key)} <${field.kind === "number" ? "n" : "value"}>`, field.text);
    if (field.kind === "number") option.argParser(Number);
    command.addOption(option);
    attributes.set(option.attributeName(), field.key);
  }
  if (op.examples?.length) {
    command.addHelpText("after", `\n사용 예시:\n${op.examples.map((e) => `  ${e}`).join("\n")}`);
  }

  command.action(async (_values: unknown, self: Command) => {
    const values = self.optsWithGlobals<Record<string, unknown> & GlobalOptions>();
    const args: Record<string, unknown> = {};
    for (const [attribute, key] of attributes) {
      if (values[attribute] !== undefined) args[key] = values[attribute];
    }
    let runner: Runner | undefined;
    try {
      runner = options.connect(values);
      const answer = await runner(op, args);
      options.write.out(values.json ? JSON.stringify(answer) : JSON.stringify(answer, null, 2));
    } catch (error) {
      const refusal = toOpError(error);
      options.write.err(`${refusal.code}: ${refusal.message}`);
      process.exitCode = 1;
    } finally {
      await runner?.close();
    }
  });
}

/** The `aiku` command. Its subcommands come from the @aiku/core catalog: `aiku <area> <action>`. */
export function createProgram({
  connect = connectAgent,
  write = { out: (text) => console.log(text), err: (text) => console.error(text) },
}: ProgramOptions = {}): Command {
  const program = new Command("aiku")
    .description("AIKU 운영 연산을 터미널에서 실행합니다.")
    .version(`aiku ${packageJson.version} (core ${CORE_VERSION})`, "-v, --version")
    .option("--local", "로컬 Supabase 스택에 연결합니다 (.env.agent.local의 AIKU_AGENT_DB_URL).")
    .option("--as <member-id>", "실행 주체의 회원 id. 기본값 AIKU_ACTOR.")
    .option("--json", "결과를 한 줄의 JSON으로 출력합니다.")
    .showHelpAfterError();

  const areas = new Map<string, Command>();
  for (const op of catalog) {
    const [area] = op.command;
    let parent = areas.get(area);
    if (!parent) {
      parent = program.command(area).description(`${area} 연산`);
      areas.set(area, parent);
    }
    addOperation(parent, op, { connect, write });
  }
  return program;
}
