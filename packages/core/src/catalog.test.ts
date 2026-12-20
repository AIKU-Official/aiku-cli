import { describe, expect, it } from "vitest";
import { z } from "zod";
import { catalog } from "./index";

describe("catalog", () => {
  it("only reads, for now", () => {
    expect(catalog.length).toBeGreaterThan(0);
    for (const op of catalog) {
      expect(op.risk, op.name).toBe("read");
      expect(op.capability, op.name).toMatch(/:read$/);
    }
  });

  it("names each database function after its tool", () => {
    for (const op of catalog) expect(op.rpc, op.name).toBe(op.toolName);
  });

  it("gives every argument a description an agent can read", () => {
    for (const op of catalog) {
      const schema = z.toJSONSchema(op.input) as {
        properties?: Record<string, { description?: string }>;
      };
      for (const [field, property] of Object.entries(schema.properties ?? {})) {
        expect(property.description, `${op.name}.${field}`).toBeTruthy();
      }
    }
  });

  it("answers the request the plan was written for", () => {
    const atRisk = catalog.find((op) => op.name === "points.at_risk");
    expect(atRisk?.examples).toContain("26-2 세미나 미수료 위험 명단");
    expect(atRisk?.input.parse({ season: "26-2", kind: "세미나" })).toEqual({
      season: "26-2",
      kind: "세미나",
    });
  });
});
