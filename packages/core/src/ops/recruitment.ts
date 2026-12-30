import { z } from "zod";
import { defineOp } from "../define-op";
import { rpc } from "../fields";

/** Recruiting rounds, as the home page and Contact announce them. */
export const recruitmentOps = [
  defineOp({
    name: "recruitment.current",
    summary:
      "현재 안내 중이거나 다음에 안내할 리크루팅 회차의 일정(합격자 발표일 포함)과 지원 링크를 조회합니다.",
    capability: "recruitments:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("recruitment_current"),
    examples: ["aiku recruitment current"],
    requests: ["다음 기수 리크루팅 언제 마감이야?", "9기 합격자 발표 언제야?"],
  }),
  defineOp({
    name: "recruitments.list",
    summary:
      "전체 리크루팅 회차를 최신순으로 조회합니다. 현재 기수와 차기 기수의 회장, 부회장, 기술학술부장, 그리고 access.set으로 recruiting을 배정받은 회원이 이용할 수 있습니다.",
    capability: "recruiting:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("recruitments_list"),
    examples: ["aiku recruitments list"],
    requests: ["지금까지 리크루팅 일정 다 보여줘"],
  }),
] as const;
