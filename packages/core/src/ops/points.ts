import { z } from "zod";
import { defineOp } from "../define-op";
import {
  date,
  dryRun,
  generation,
  kind,
  member,
  memberSelector,
  rpc,
  season,
  SEASONS,
} from "../fields";

/**
 * Points: what members have, who is at risk of retaking, and an officer's own
 * adjustments, given to a set of members at once as one point event; and
 * starting everyone again from zero.
 */
export const pointsOps = [
  defineOp({
    name: "points.summary",
    summary: "회원 한 명의 집계 기간 활동 점수 합계와 내역, 재이수 기준 해당 여부를 조회합니다.",
    capability: "points:read",
    risk: "read",
    input: z.object({ member, generation, season }),
    rpc: rpc("points_summary"),
    examples: ['aiku points summary --member "홍길동" --season 26-2'],
    requests: ["홍길동 활동 점수 몇 점이야?"],
  }),
  defineOp({
    name: "points.at_risk",
    summary:
      "활동 점수 합계가 재이수 기준 이하인 회원을 조회합니다. within으로 기준에 근접한 회원을 포함하고, kind로 해당 일정의 대상 회원과 출결로 범위를 제한합니다.",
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
        .describe("재이수 기준에 더할 여유 점수. 2를 지정하면 기준+2점 이하까지 포함합니다."),
    }),
    rpc: rpc("points_at_risk"),
    examples: [
      "aiku points at-risk --season 26-2 --kind seminar",
      "aiku points at-risk --within 2",
    ],
    requests: [
      "26-2 세미나 미수료 위험 명단",
      "이번 학기 재이수 위험인 사람",
      "재이수 기준까지 2점 남은 사람도 보여줘",
    ],
  }),
  defineOp({
    name: "points.rules",
    summary:
      "활동 점수 규칙의 코드, 이름, 점수를 조회합니다. 출결로 산정하는 규칙은 적용되는 일정 종류와 상태를 포함합니다.",
    capability: "points:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("points_rules"),
    examples: ["aiku points rules"],
    requests: ["활동 점수 규칙 보여줘", "스터디장은 몇 점이야?"],
  }),
  defineOp({
    name: "points.add",
    summary:
      "선택한 회원에게 동일한 활동 점수를 일괄 부여합니다. points는 운영진 가점 또는 감점(0.5 단위)으로, rule은 해당 규칙의 점수로 기록합니다. OB는 대상에서 제외됩니다.",
    capability: "points:write",
    risk: "low",
    input: z.object({
      ...memberSelector,
      points: z
        .number()
        .multipleOf(0.5, { error: "points는 0.5 단위여야 합니다. 예: -1, 0.5, 2." })
        .optional()
        .describe(
          "점수. 0이 아닌 0.5 단위 값이며 감점은 음수입니다. 예: -1. rule과 함께 사용할 수 없습니다.",
        ),
      rule: z
        .string()
        .min(1)
        .optional()
        .describe(
          "활동 점수 규칙의 코드. 예: study_leader, study_member, special_event. points_rules로 조회합니다. 출결로 산정하는 규칙은 지정할 수 없습니다.",
        ),
      quantity: z
        .number()
        .int()
        .min(1)
        .optional()
        .describe("rule 적용 횟수. 기본값 1. points와 함께 사용할 수 없습니다."),
      title: z.string().min(1).describe('사유. 예: "세미나 무단 불참".'),
      date: date
        .optional()
        .describe(
          "적용일(YYYY-MM-DD). 생략 시 오늘. 시즌은 이 날짜로 결정되며, 활동 점수를 집계하지 않는 시즌은 거부합니다.",
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("points_add"),
    examples: [
      'aiku points add --members "홍길동, 김철수" --points -1 --title "지각"',
      'aiku points add --generation 8 --grade senior --rule study_leader --title "스터디 진행"',
    ],
    requests: [
      "홍길동, 김철수 지각 감점 1점",
      "9기 전원 가점 0.5점",
      "8기 시니어 스터디장 점수 줘",
    ],
  }),
  defineOp({
    name: "points.remove",
    summary:
      "활동 점수 항목 하나를 취소합니다. 회원을 지정하면 해당 회원에게서만, 지정하지 않으면 부여된 전원에게서 취소합니다.",
    capability: "points:write",
    risk: "low",
    destructive: true,
    input: z.object({
      event: z.uuid().describe("활동 점수 항목의 id. points_summary 내역의 event 값."),
      ...memberSelector,
      dry_run: dryRun,
    }),
    rpc: rpc("points_remove"),
    examples: [
      "aiku points remove --event <event-id>",
      'aiku points remove --event <event-id> --members "홍길동"',
    ],
    requests: ["홍길동한테 준 지각 감점 취소해줘", "어제 준 가점 전부 취소"],
  }),
  defineOp({
    name: "points.reset",
    summary:
      "지정한 시즌까지 전체 회원의 활동 점수를 0점으로 초기화합니다. 직접 부여한 점수는 삭제하고, 출결과 우수 프로젝트 기록은 유지하되 집계에서 제외합니다. history_undo로 되돌릴 수 있습니다. 전체 회원이 변경되므로 먼저 dry_run으로 대상 시즌과 인원을 제시해야 합니다.",
    capability: "points:write",
    risk: "low",
    destructive: true,
    input: z.object({
      through: z
        .string()
        .min(1)
        .describe(
          `초기화할 마지막 시즌(포함): ${SEASONS}. 아직 시작하지 않은 시즌은 지정할 수 없습니다.`,
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("points_reset"),
    examples: ["aiku points reset --through 26-2 --dry-run", "aiku points reset --through 26-2"],
    requests: [
      "26-2까지 활동 점수 전부 0점으로 초기화해줘",
      "지난 시즌까지 점수 다 지우고 새로 시작하자",
    ],
  }),
] as const;
