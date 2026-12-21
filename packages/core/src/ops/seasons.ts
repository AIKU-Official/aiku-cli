import { z } from "zod";
import { defineOp } from "../define-op";
import { rpc, season } from "../fields";

/** Seasons: the unit of time everything else is counted in. */
export const seasonsOps = [
  defineOp({
    name: "seasons.resolve",
    summary: "시즌의 기간과, 그 시즌이 함께 세는 상벌점 기간을 알려 줍니다.",
    capability: "seasons:read",
    risk: "read",
    input: z.object({ season }),
    rpc: rpc("seasons_resolve"),
    examples: ["이번 시즌은 언제까지야?", "26-여름은 어느 상벌점 기간에 들어가?"],
  }),
] as const;
