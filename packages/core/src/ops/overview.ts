import { z } from "zod";
import { defineOp } from "../define-op";
import { rpc, season } from "../fields";

/** How the society stands in one period, as the officers' overview plots it. */
export const overviewOps = [
  defineOp({
    name: "overview.stats",
    summary:
      "한 집계 기간(두 시즌)의 운영 현황을 조회합니다. 활동 기수별 월별 출석률(months)과 활동별 출석률(programs), 주니어와 시니어별 활동 점수, 무단결석 횟수, 발표 횟수(members)를 포함합니다. 출석률은 저장된 출석부의 참석 대상 회원만 집계하며, 지각과 인정 지각은 출석으로 계산합니다. 활동 점수를 집계하지 않는 기간의 점수는 null입니다.",
    capability: "overview:read",
    risk: "read",
    input: z.object({ season }),
    rpc: rpc("overview_stats"),
    examples: ["aiku overview stats", "aiku overview stats --season 26-2"],
    requests: ["이번 시즌 기수별 출석률 어때?", "아직 발표 안 한 사람 누구야?"],
  }),
] as const;
