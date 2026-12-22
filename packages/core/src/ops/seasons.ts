import { z } from "zod";
import { defineOp } from "../define-op";
import { rpc, season } from "../fields";

/** Seasons: the unit of time everything else is counted in. */
export const seasonsOps = [
  defineOp({
    name: "seasons.resolve",
    summary:
      "시즌의 기간, 해당 시즌이 속한 활동 점수 집계 기간, 활동 점수 집계 여부(counts_points)를 조회합니다.",
    capability: "seasons:read",
    risk: "read",
    input: z.object({ season }),
    rpc: rpc("seasons_resolve"),
    examples: ["aiku seasons resolve", "aiku seasons resolve --season 26-summer"],
    requests: ["이번 시즌은 언제까지야?", "26-여름은 어느 활동 점수 기간에 들어가?"],
  }),
] as const;
