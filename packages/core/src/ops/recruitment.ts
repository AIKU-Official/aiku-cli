import { z } from "zod";
import { defineOp } from "../define-op";
import { rpc } from "../fields";

/** Recruiting rounds, as the home page and Contact announce them. */
export const recruitmentOps = [
  defineOp({
    name: "recruitment.current",
    summary:
      "현재 안내 중이거나 다음에 안내할 모집 회차의 일정(합격자 발표일 포함)과 지원 링크를 조회합니다.",
    capability: "recruitments:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("recruitment_current"),
    examples: ["aiku recruitment current"],
    requests: ["다음 기수 모집 언제 마감이야?", "9기 합격자 발표 언제야?"],
  }),
] as const;
