import { z } from "zod";
import { defineOp } from "../define-op";
import { date, dryRun, generation, kind, member, memberSelector, rpc, season } from "../fields";

/**
 * Points: what members have, who is at risk of retaking, and an officer's own
 * adjustments, given to a set of members at once as one point event; and
 * starting everyone again from zero.
 */
export const pointsOps = [
  defineOp({
    name: "points.summary",
    summary: "한 회원의 활동 점수 기간 합계와 내역, 재이수 기준에 해당하는지를 봅니다.",
    capability: "points:read",
    risk: "read",
    input: z.object({ member, generation, season }),
    rpc: rpc("points_summary"),
    examples: ["홍길동 활동 점수 몇 점이야?"],
  }),
  defineOp({
    name: "points.at_risk",
    summary:
      "활동 점수 합계가 재이수 기준 이하인 회원 명단을 뽑습니다. within을 주면 기준에 가까운 회원도 넣고, kind를 주면 그 일정에 나오는 회원만 그 일정의 출결과 함께 봅니다.",
    capability: "points:read",
    risk: "read",
    input: z.object({
      season,
      kind,
      within: z
        .number()
        .min(0)
        .max(20)
        .optional()
        .describe("기준보다 이만큼 높은 합계까지 넣습니다. 2면 기준+2점 이하."),
    }),
    rpc: rpc("points_at_risk"),
    examples: [
      "26-2 세미나 미수료 위험 명단",
      "이번 학기 재이수 위험인 사람",
      "재이수 기준까지 2점 남은 사람도 보여줘",
    ],
  }),
  defineOp({
    name: "points.rules",
    summary:
      "활동 점수 규칙(코드, 이름, 점수)을 봅니다. 출결로 매겨지는 규칙은 어느 일정의 지각·결석인지도 함께 나옵니다.",
    capability: "points:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("points_rules"),
    examples: ["활동 점수 규칙 보여줘", "스터디장은 몇 점이야?"],
  }),
  defineOp({
    name: "points.add",
    summary:
      "고른 회원들에게 같은 활동 점수를 한 번에 줍니다. points(0.5 단위, 예: -1)는 운영진 가점·감점으로, rule은 그 규칙대로 매깁니다. OB는 받지 않습니다.",
    capability: "points:write",
    risk: "low",
    input: z.object({
      ...memberSelector,
      points: z
        .number()
        .multipleOf(0.5, { error: "points는 0.5 단위로 주세요. 예: -1, 0.5, 2." })
        .optional()
        .describe("점수. 0이 아닌 0.5 단위로, 감점은 음수(예: -1). rule과 함께 쓰지 않습니다."),
      rule: z
        .string()
        .min(1)
        .optional()
        .describe(
          "활동 점수 규칙의 코드나 이름(예: 스터디 참여 (스터디장)). points_rules로 목록을 봅니다. 출결로 매겨지는 규칙은 받지 않습니다.",
        ),
      quantity: z
        .number()
        .int()
        .min(1)
        .optional()
        .describe("rule을 몇 번 줄지. 기본 1. points와 함께 쓰지 않습니다."),
      title: z.string().min(1).describe("이유. 예: 12회 세미나 무단 불참."),
      date: date
        .optional()
        .describe(
          "날짜, 2026-12-22처럼. 빼면 오늘. 이 날짜가 시즌을 정하고, 활동 점수를 세지 않는 시즌이면 거절합니다.",
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("points_add"),
    examples: ["이찬, 김용주 지각 감점 1점", "9기 전원 가점 0.5점", "8기 시니어 스터디장 점수 줘"],
  }),
  defineOp({
    name: "points.remove",
    summary:
      "활동 점수 항목 하나를 되돌립니다. 회원을 고르면 그 회원들에게서만, 고르지 않으면 받은 사람 모두에게서 뺍니다.",
    capability: "points:write",
    risk: "low",
    input: z.object({
      event: z.uuid().describe("활동 점수 항목의 id. points_summary 내역의 event에서 얻습니다."),
      ...memberSelector,
      dry_run: dryRun,
    }),
    rpc: rpc("points_remove"),
    examples: ["이찬한테 준 지각 감점 취소해줘", "어제 준 가점 전부 취소"],
  }),
  defineOp({
    name: "points.reset",
    summary:
      "주어진 시즌까지 모두의 활동 점수를 0점으로 만듭니다. 직접 준 점수는 지우고, 출결과 우수 프로젝트 기록은 그대로 두되 활동 점수로 세지 않습니다. history_undo로 되돌릴 수 있습니다. 모든 회원이 바뀌니, 먼저 dry_run으로 어느 시즌의 몇 명이 바뀌는지 보여 주세요.",
    capability: "points:write",
    risk: "low",
    input: z.object({
      through: z
        .string()
        .min(1)
        .describe(
          "이 시즌까지(이 시즌도 넣어) 0점으로 만듭니다: 26-1, 26-여름, 26-2, 26-겨울 (26-S, 2026-W도 됩니다). 아직 시작하지 않은 시즌은 받지 않습니다.",
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("points_reset"),
    examples: [
      "26-2까지 활동 점수 전부 0점으로 초기화해줘",
      "지난 시즌까지 점수 다 지우고 새로 시작하자",
    ],
  }),
] as const;
