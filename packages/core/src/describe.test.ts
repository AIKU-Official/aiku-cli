import { describe, expect, it } from "vitest";
import { catalog, describeCatalog, describeOp } from "./index";

describe("describeCatalog", () => {
  it("lists every operation as JSON, without the database function", () => {
    const described = describeCatalog(catalog);
    expect(described.map((op) => op.name)).toEqual(catalog.map((op) => op.name));
    for (const op of described) expect(op).not.toHaveProperty("rpc");
    // It survives a round trip through JSON, as the gateway sends it.
    expect(JSON.parse(JSON.stringify(described))).toEqual(described);
  });

  it("gives each input as a JSON Schema of draft 2020-12", () => {
    const find = describeOp(catalog.find((op) => op.name === "members.find")!);
    expect(find).toMatchObject({
      toolName: "members_find",
      command: ["members", "find"],
      capability: "members:read",
      risk: "read",
    });
    expect(find.input).toMatchObject({
      $schema: "https://json-schema.org/draft/2020-12/schema",
      type: "object",
      required: ["query"],
      properties: { query: { type: "string" }, generation: { type: "integer" } },
    });
  });
});
