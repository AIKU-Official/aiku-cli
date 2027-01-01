import { z } from "zod";
import { defineOp } from "../define-op";
import { rpc } from "../fields";

/**
 * The official days of a generation, each with one name that the arguments and the
 * answers of every operation use. Three are entered, recruiting_start_day,
 * recruiting_close_day and recruiting_final_day with the round (recruitments.*), and
 * ot_day in the calendar (kind ot). The rest follow from them and are never entered:
 * shared_rights_day = recruiting_start_day, handover_day = recruiting_final_day + 1 day,
 * season_start_day = ot_day. The database keeps the names and the rules in official_days.
 */
export const daysOps = [
  defineOp({
    name: "days.list",
    summary:
      "한 기수의 공식 날짜를 조회합니다. 이름(code)은 모든 연산에서 동일합니다: recruiting_start_day(리크루팅 시작일), recruiting_close_day(리크루팅 마감일), recruiting_final_day(최종합격자 발표일), ot_day(OT), shared_rights_day(공동 권한 시작일), handover_day(권한 전환일), season_start_day(시즌 시작일). 공동 권한 시작일은 리크루팅 시작일과 같고, 권한 전환일은 최종합격자 발표일의 다음 날이며, 시즌 시작일은 OT 날짜와 같습니다(OT를 등록하기 전에는 1월 1일 또는 7월 1일). 리크루팅 회차가 없는 기수의 공동 권한 시작일과 권한 전환일은 첫 시즌 시작일입니다. 이 세 날짜는 직접 지정할 수 없으며, follows는 기준이 되는 날짜의 code, days_after는 기준일로부터의 일수입니다. 정해지지 않은 날짜의 day는 null입니다. 리크루팅의 날짜는 recruitments.update로, OT는 sessions.add 또는 sessions.update로 변경합니다.",
    capability: "recruiting:read",
    risk: "read",
    input: z.object({
      generation: z
        .number()
        .int()
        .min(0)
        .optional()
        .describe("조회할 기수 번호. 예: 10. 생략 시 리크루팅 중인 차기 기수, 없으면 현재 기수."),
    }),
    rpc: rpc("days_list"),
    examples: ["aiku days list", "aiku days list --generation 10"],
    requests: [
      "권한 전환일이 언제야?",
      "차기 임원진 권한은 언제부터 적용돼?",
      "10기 리크루팅부터 OT까지 날짜 정리해줘",
    ],
  }),
] as const;
