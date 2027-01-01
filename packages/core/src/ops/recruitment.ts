import { z } from "zod";
import { defineOp } from "../define-op";
import { rpc } from "../fields";

/**
 * Recruiting rounds, as the home page and Contact announce them. Their days have the
 * names of ops/days.ts.
 */
export const recruitmentOps = [
  defineOp({
    name: "recruitment.current",
    summary:
      "현재 안내 중이거나 다음에 안내할 리크루팅 회차의 일정과 지원 링크를 조회합니다. recruiting_start_day는 리크루팅 시작일, recruiting_close_day는 리크루팅 마감일, recruiting_final_day는 최종합격자 발표일입니다.",
    capability: "recruitments:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("recruitment_current"),
    examples: ["aiku recruitment current"],
    requests: ["다음 기수 리크루팅 언제 마감이야?", "최종합격자 발표일이 언제야?"],
  }),
  defineOp({
    name: "recruitments.list",
    summary:
      "전체 리크루팅 회차를 최신순으로 조회합니다. 회차마다 공동 권한 시작일(shared_rights_day)과 권한 전환일(handover_day)을 포함합니다. 기술학술부장 이상의 권한을 가진 회원이 이용할 수 있습니다.",
    capability: "recruiting:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("recruitments_list"),
    examples: ["aiku recruitments list"],
    requests: ["지금까지 리크루팅 일정 다 보여줘"],
  }),
] as const;
