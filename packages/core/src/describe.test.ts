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
      requests: ["김씨 성 가진 8기 찾아줘"],
    });
    expect(find.examples[0]).toBe('aiku members find --query "홍"');
    expect(find.input).toMatchObject({
      $schema: "https://json-schema.org/draft/2020-12/schema",
      type: "object",
      required: ["query"],
      properties: { query: { type: "string" }, generation: { type: "integer" } },
    });
  });

  it("names the arguments that carry files, and only for operations that take them", () => {
    const add = describeOp(catalog.find((op) => op.name === "talks.files_add")!);
    expect(add.uploads).toEqual([{ arg: "files", many: true, kind: "pdf" }]);
    const set = describeOp(catalog.find((op) => op.name === "projects.files_set")!);
    expect(set.uploads).toEqual([
      { arg: "presentation", many: false, kind: "pdf" },
      { arg: "images_add", many: true, kind: "image" },
    ]);
    expect(set.input).toMatchObject({
      properties: {
        presentation: {
          anyOf: [{ type: "object", required: ["name", "bytes"] }, { type: "null" }],
        },
        images_add: { type: "array", items: { type: "object" } },
      },
    });
    const remove = describeOp(catalog.find((op) => op.name === "talks.files_remove")!);
    expect(remove).not.toHaveProperty("uploads");
    expect(
      describeCatalog(catalog)
        .filter((op) => op.uploads)
        .map((op) => op.name),
    ).toEqual(["talks.files_add", "projects.files_set"]);
  });
});
