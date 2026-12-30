import { z } from "zod";
import { defineOp } from "../define-op";
import {
  attendanceStatus,
  date,
  dryRun,
  kind,
  KINDS,
  list,
  memberSelector,
  number,
  PROGRAMS,
  replacement,
  rpc,
  season,
} from "../fields";

/**
 * A set of sessions, as SQL's WHERE: one session by id, or a numbered program's
 * sessions by season, kind and numbers. The database (ops.select_sessions) reads
 * exactly these keys and names any number the season lacks.
 */
const sessionSelector = {
  session: z
    .uuid()
    .optional()
    .describe(
      "일정 하나의 id. sessions_list로 조회합니다. 행사, 공지 등 회차가 없는 일정은 id로만 지정할 수 있습니다. season, kind, number와 함께 사용할 수 없습니다.",
    ),
  season,
  kind: kind.describe(`회차가 있는 프로그램의 코드: ${PROGRAMS}.`),
  number,
  numbers: z
    .union([z.array(z.number().int().positive()).min(1), z.string().min(1)])
    .optional()
    .describe(
      '복수 회차. 배열 [3, 4], 목록 "3,4", 범위 "5-8"을 지원합니다. number와 함께 사용할 수 없습니다.',
    ),
};

/** The selector for exactly one session. */
const oneSession = {
  session: sessionSelector.session,
  season: sessionSelector.season,
  kind: sessionSelector.kind,
  number: sessionSelector.number,
};

const marked = (who: string) =>
  replacement(
    `${who} 회원 이름 또는 id 목록. 동명이인은 "홍길동(7)" 형식으로 지정합니다.`,
  ).optional();

/** Writes to AIKU's calendar and to attendance, each over many rows at once. */
export const calendarWriteOps = [
  defineOp({
    name: "session_kinds.list",
    summary:
      "일정 종류의 코드와 이름, 상위 프로그램(program), 회차 유무, 출결 관리 여부, 출결 상태의 코드와 이름을 조회합니다.",
    capability: "sessions:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("session_kinds_list"),
    examples: ["aiku session-kinds list"],
    requests: ["일정 종류 뭐 있어?", "출결 상태는 어떤 게 있어?"],
  }),
  defineOp({
    name: "sessions.add",
    summary:
      "한 종류의 일정을 여러 날짜에 일괄 추가합니다. 날짜는 dates로 나열하거나 매주 반복인 경우 from과 weeks로 지정합니다. 회차가 있는 프로그램은 start_number부터 날짜순으로 회차를 부여하고, 그 외 일정은 title을 지정합니다. OT(kind ot)의 날짜는 그 winter 또는 summer 시즌의 시작일이 되며, 변경된 시즌 기간은 결과의 season_days로 확인할 수 있습니다.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      kind: z
        .string()
        .min(1)
        .describe(`일정 종류의 코드: ${KINDS}. session_kinds_list로 조회합니다.`),
      dates: list(
        '날짜 목록. 배열 ["2027-03-04", "2027-03-11"] 또는 "2027-03-04, 2027-03-11". from, weeks와 함께 사용할 수 없습니다.',
      ).optional(),
      from: date
        .optional()
        .describe("매주 반복하는 일정의 첫 날짜(YYYY-MM-DD). weeks와 함께 지정합니다."),
      weeks: z.number().int().min(1).max(52).optional().describe("from부터 매주 반복할 횟수."),
      start_number: z
        .number()
        .int()
        .positive()
        .optional()
        .describe(
          "회차가 있는 프로그램의 첫 회차. 날짜순으로 이어서 부여합니다. 기존 회차와 중복되면 거부합니다.",
        ),
      title: z
        .string()
        .min(1)
        .optional()
        .describe(
          '회차가 없는 일정의 이름. 예: "개강총회". 회차가 있는 프로그램에는 지정할 수 없습니다.',
        ),
      ends_on: date
        .optional()
        .describe("여러 날에 걸친 일정의 종료일. 날짜가 하나인 경우에만 지정할 수 있습니다."),
      note: z.string().min(1).optional().describe('추가하는 모든 일정의 비고. 예: "뒤풀이".'),
      dry_run: dryRun,
    }),
    rpc: rpc("sessions_add"),
    examples: [
      "aiku sessions add --kind seminar --from 2027-03-04 --weeks 8 --start-number 1",
      'aiku sessions add --kind mt --dates 2027-03-06 --title "MT"',
    ],
    requests: [
      "2027-03-04부터 매주 목요일 세미나 8주, 1회부터",
      "27-겨울 시니어 모멘텀 1월 13일, 20일, 27일에 1회부터 추가",
      "3월 6일 MT 추가",
    ],
  }),
  defineOp({
    name: "sessions.update",
    summary:
      "선택한 일정을 수정합니다. note와 shift_days는 복수 일정에, date, ends_on, title과 new_kind(회차가 없는 일정), new_number(회차가 있는 프로그램)는 일정 하나에만 적용할 수 있습니다. OT(kind ot)의 날짜는 그 winter 또는 summer 시즌의 시작일이 되며, 변경된 시즌 기간은 결과의 season_days로 확인할 수 있습니다.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      ...sessionSelector,
      date: date
        .optional()
        .describe(
          "새 날짜(YYYY-MM-DD). 일정 하나에만 적용합니다. 회차가 있는 프로그램은 회차를 함께 계산하는 기간(winter와 1, summer와 2) 안에서만 변경할 수 있습니다.",
        ),
      shift_days: z
        .number()
        .int()
        .optional()
        .describe(
          "선택한 일정 전체를 이동할 일수. 7은 한 주 연기, -7은 한 주 앞당김. date와 함께 사용할 수 없습니다.",
        ),
      ends_on: z
        .union([date, z.literal("")])
        .optional()
        .describe('여러 날에 걸친 일정의 종료일. ""을 지정하면 하루 일정으로 변경합니다.'),
      title: z
        .string()
        .min(1)
        .optional()
        .describe("회차가 없는 일정의 새 이름. 회차가 있는 프로그램의 제목은 회차로 결정됩니다."),
      new_number: z
        .number()
        .int()
        .positive()
        .optional()
        .describe("회차가 있는 프로그램의 새 회차."),
      new_kind: z
        .string()
        .min(1)
        .optional()
        .describe(
          `회차가 없는 일정의 새 종류: ${KINDS}. 회차가 있는 프로그램에는 사용할 수 없습니다.`,
        ),
      note: z.string().optional().describe('새 비고. ""을 지정하면 삭제합니다.'),
      dry_run: dryRun,
    }),
    rpc: rpc("sessions_update"),
    examples: [
      "aiku sessions update --season 26-2 --kind seminar --numbers 5-8 --shift-days 7",
      "aiku sessions update --kind seminar --number 3 --date 2026-10-02",
    ],
    requests: [
      "26-2 세미나 5회부터 8회까지 한 주씩 미뤄줘",
      "세미나 3회 날짜 2026-10-02로 바꿔",
      "세미나 4회에 메모 '중간고사 주간' 달아줘",
    ],
  }),
  defineOp({
    name: "sessions.remove",
    summary:
      "선택한 일정을 삭제합니다. 해당 일정의 출결과 발표(발표자료 포함)도 함께 삭제되므로 먼저 dry_run으로 삭제되는 건수를 제시해야 합니다.",
    capability: "sessions:write",
    risk: "low",
    destructive: true,
    input: z.object({ ...sessionSelector, dry_run: dryRun }),
    rpc: rpc("sessions_remove"),
    examples: ["aiku sessions remove --season 26-2 --kind seminar --numbers 9,10 --dry-run"],
    requests: ["26-2 세미나 9회 지워줘", "잘못 넣은 세미나 9, 10회 삭제"],
  }),
  defineOp({
    name: "attendance.set",
    summary:
      "선택한 일정에서 선택한 회원의 출결을 동일한 상태로 일괄 기록하고, 일정별로 회원의 변경 전후 상태를 반환합니다. 일정 당시의 등급을 기준으로 출결 대상이 아닌 회원이 포함되면 거부하며, 진행 예정인 일정에는 excused_absent와 excused_late만 기록할 수 있습니다.",
    capability: "attendance:write",
    risk: "low",
    input: z.object({
      ...sessionSelector,
      ...memberSelector,
      status: attendanceStatus,
      reason: z
        .string()
        .optional()
        .describe('사유. 예: "수업". 생략 시 상태가 변경되지 않은 기록의 기존 사유를 유지합니다.'),
      dry_run: dryRun,
    }),
    rpc: rpc("attendance_set"),
    examples: [
      'aiku attendance set --season 26-2 --kind seminar --number 3 --members "홍길동, 김철수" --status absent',
      'aiku attendance set --kind seminar --numbers 3,4 --members "홍길동" --status excused_absent --reason "수업"',
      "aiku attendance set --kind seminar --number 5 --generation 9 --status present",
    ],
    requests: [
      "26-2 세미나 3회 홍길동, 김철수 결석 처리",
      "세미나 3, 4회 홍길동 인정결석, 사유 수업",
      "세미나 5회 9기 전원 출석",
    ],
  }),
  defineOp({
    name: "attendance.take",
    summary:
      "일정 하나의 출석부를 일괄 기록합니다. 출석하지 않은 회원만 상태별로 지정하면 나머지 대상자 전원을 출석으로 기록하며, 기존 기록은 새 출석부로 대체합니다. 대상자는 주니어와 시니어이며, 일정 당시의 등급을 기준으로 DeepIntoDeep, Junior Momentum, JUNIORTHON은 주니어만, Senior Momentum은 시니어만 포함합니다. 진행 예정인 일정에는 인정결석과 인정 지각만 미리 기록할 수 있고, 나머지는 미기록으로 남습니다. 결과의 totals는 상태별 인원, changed는 변경된 회원입니다.",
    capability: "attendance:write",
    risk: "low",
    destructive: true,
    input: z.object({
      ...oneSession,
      absent: marked("무단결석한"),
      late: marked("무단지각한"),
      excused_absent: marked("인정결석한"),
      excused_late: marked("인정 지각한"),
      present: replacement(
        "출석한 회원의 전체 목록. 지정하면 어느 목록에도 없는 회원은 미기록으로 남습니다. 생략 시 나머지 대상자 전원을 출석으로 기록합니다.",
      ).optional(),
      reasons: z
        .union([z.array(z.string().min(1)), z.string()])
        .optional()
        .describe(
          '지각, 결석한 회원의 사유 목록. "이름: 사유" 형식으로 지정합니다. 예: ["홍길동: 수업"]. 사유에 쉼표가 있으면 배열로 지정합니다. 지정하면 기존 사유 전체를 대체하며, 생략 시 상태가 변경되지 않은 기록의 기존 사유를 유지합니다.',
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("attendance_take"),
    examples: [
      'aiku attendance take --season 26-2 --kind seminar --number 3 --absent "홍길동, 김철수"',
      'aiku attendance take --kind seminar --number 3 --late "홍길동" --excused-absent "김철수" --reasons "김철수: 수업"',
    ],
    requests: [
      "26-2 세미나 3회 출석 체크, 홍길동이랑 김철수만 안 왔어",
      "오늘 세미나 전원 출석, 홍길동은 지각",
    ],
  }),
  defineOp({
    name: "attendance.clear",
    summary: "선택한 일정에서 선택한 회원의 출결 기록을 삭제하여 미기록 상태로 변경합니다.",
    capability: "attendance:write",
    risk: "low",
    destructive: true,
    input: z.object({ ...sessionSelector, ...memberSelector, dry_run: dryRun }),
    rpc: rpc("attendance_clear"),
    examples: ["aiku attendance clear --season 26-2 --kind seminar --numbers 3,4 --generation 9"],
    requests: ["세미나 3회 홍길동 출결 지워줘", "26-2 세미나 3, 4회 9기 출결 기록 삭제"],
  }),
] as const;
