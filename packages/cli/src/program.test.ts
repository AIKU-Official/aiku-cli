import { describe, expect, it } from "vitest";

import { createProgram } from "./program";

describe("aiku", () => {
  it("prints its version", async () => {
    const program = createProgram().exitOverride();
    let printed = "";
    program.configureOutput({ writeOut: (text) => (printed += text) });
    await expect(program.parseAsync(["node", "aiku", "--version"])).rejects.toThrow();
    expect(printed).toMatch(/^aiku \d+\.\d+\.\d+ \(core \d+\.\d+\.\d+\)\n$/);
  });
});
