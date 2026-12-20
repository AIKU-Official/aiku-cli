import { Command } from "commander";

import { CORE_VERSION } from "@aiku/core";

import packageJson from "../package.json" with { type: "json" };

/** The `aiku` command. Its subcommands come from the @aiku/core catalog. */
export function createProgram(): Command {
  return new Command("aiku")
    .description("AIKU 운영 연산을 터미널에서 실행합니다.")
    .version(`aiku ${packageJson.version} (core ${CORE_VERSION})`, "-v, --version")
    .showHelpAfterError();
}
