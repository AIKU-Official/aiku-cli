import { z } from "zod";
import { defineOp } from "../define-op";
import { date, dryRun, list, memberSelector, number, rpc, season } from "../fields";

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
      "일정 하나의 id. sessions_list에서 얻습니다. 행사·공지처럼 회차가 없는 일정은 이것으로만 고릅니다. season·kind·number와 함께 쓰지 않습니다.",
    ),
  season: season.describe(
    "프로그램이 열린 시즌: 26-1, 26-여름, 26-2, 26-겨울. 빼면 오늘이 속한 시즌.",
  ),
  kind: z
    .string()
    .min(1)
    .optional()
    .describe(
      "회차가 있는 프로그램의 이름이나 코드: 세미나, DeepIntoDeep, 주니어 모멘텀, 시니어 모멘텀.",
    ),
  number,
  numbers: z
    .union([z.array(z.number().int().positive()).min(1), z.string().min(1)])
    .optional()
    .describe('여러 회차: [3, 4], 또는 "3, 4", "5-8"처럼. number와 함께 쓰지 않습니다.'),
};

/** Status of an attendance mark, by its Korean name or code. */
const status = z
  .string()
  .min(1)
  .describe(
    "출결: 출석, 지각(무단지각), 인정 지각, 결석(무단결석), 인정결석. present, late, excused_late, absent, excused_absent도 됩니다.",
  );

/** Writes to AIKU's calendar and to attendance, each over many rows at once. */
export const calendarWriteOps = [
  defineOp({
    name: "session_kinds.list",
    summary:
      "일정 종류(세미나, 행사, 공지 …)의 코드와 이름, 회차가 있는 프로그램인지, 출결을 받는지, 그리고 출결 상태의 이름을 봅니다.",
    capability: "sessions:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("session_kinds_list"),
    examples: ["일정 종류 뭐 있어?", "출결 상태는 어떤 게 있어?"],
  }),
  defineOp({
    name: "sessions.add",
    summary:
      "한 종류의 일정을 여러 날짜에 한 번에 추가합니다. 날짜는 dates로, 매주라면 from과 weeks로 줍니다. 세미나 같은 회차 프로그램은 start_number부터 날짜순으로 'N회'가 되고, 행사·공지 같은 일정은 title을 받습니다.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      kind: z
        .string()
        .min(1)
        .describe(
          "일정 종류의 이름이나 코드(예: 세미나, 필수 행사, 공지). session_kinds_list로 봅니다.",
        ),
      dates: list(
        '날짜 목록: ["2027-03-04", "2027-03-11"] 또는 "2027-03-04, 2027-03-11". from·weeks와 함께 쓰지 않습니다.',
      ).optional(),
      from: date.optional().describe("매주 일정의 첫 날짜, 2027-03-04처럼. weeks와 함께 씁니다."),
      weeks: z.number().int().min(1).max(52).optional().describe("from부터 매주 몇 번. 8이면 8주."),
      start_number: z
        .number()
        .int()
        .positive()
        .optional()
        .describe(
          "회차 프로그램의 첫 회차. 날짜순으로 이어서 매깁니다. 이미 있는 회차와 겹치면 거절됩니다.",
        ),
      title: z
        .string()
        .min(1)
        .optional()
        .describe("회차가 없는 일정의 이름(예: 개강총회). 회차 프로그램에는 쓰지 않습니다."),
      ends_on: date
        .optional()
        .describe("여러 날짜에 걸친 일정의 마지막 날. 날짜를 하나만 줄 때 씁니다."),
      note: z.string().min(1).optional().describe("모든 일정에 붙일 메모(예: 뒤풀이 있음)."),
      dry_run: dryRun,
    }),
    rpc: rpc("sessions_add"),
    examples: [
      "2027-03-04부터 매주 목요일 세미나 8주, 1회부터",
      "27-겨울 시니어 모멘텀 1월 6일, 13일, 20일에 1회부터 추가",
      "3월 2일 필수 행사 개강총회 추가",
    ],
  }),
  defineOp({
    name: "sessions.update",
    summary:
      "고른 일정을 고칩니다. 여러 개에 한 번에: note, shift_days(며칠 미루기·당기기). 하나에만: date, ends_on, title(회차가 없는 일정), new_number(회차 프로그램).",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      ...sessionSelector,
      date: date
        .optional()
        .describe("새 날짜. 일정 하나에만 씁니다. 회차 프로그램은 같은 시즌 안에서만 옮깁니다."),
      shift_days: z
        .number()
        .int()
        .optional()
        .describe(
          "고른 일정을 모두 며칠씩 옮깁니다. 7이면 한 주 미루기, -7이면 한 주 당기기. date와 함께 쓰지 않습니다.",
        ),
      ends_on: z
        .union([date, z.literal("")])
        .optional()
        .describe('여러 날짜에 걸친 일정의 마지막 날. ""이면 하루짜리로 되돌립니다.'),
      title: z
        .string()
        .min(1)
        .optional()
        .describe("회차가 없는 일정의 새 이름. 회차 프로그램의 제목은 회차로 정해집니다."),
      new_number: z.number().int().positive().optional().describe("회차 프로그램의 새 회차."),
      note: z.string().optional().describe('새 메모. ""이면 메모를 지웁니다.'),
      dry_run: dryRun,
    }),
    rpc: rpc("sessions_update"),
    examples: [
      "26-2 세미나 5회부터 8회까지 한 주씩 미뤄줘",
      "세미나 3회 날짜 2026-10-02로 바꿔",
      "세미나 4회에 메모 '중간고사 주간' 달아줘",
    ],
  }),
  defineOp({
    name: "sessions.remove",
    summary:
      "고른 일정을 지웁니다. 그 일정의 출결, 발표, 리뷰도 함께 지워지니, 먼저 dry_run으로 함께 지워질 개수를 보여 주세요.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({ ...sessionSelector, dry_run: dryRun }),
    rpc: rpc("sessions_remove"),
    examples: ["26-2 세미나 9회 지워줘", "잘못 넣은 세미나 9, 10회 삭제"],
  }),
  defineOp({
    name: "attendance.set",
    summary:
      "고른 일정들에서 고른 회원들의 출결을 한 번에 같은 상태로 적습니다. 일정마다 누구의 출결이 무엇에서 무엇으로 바뀌었는지 알려 줍니다. OB는 출결 대상이 아닙니다.",
    capability: "attendance:write",
    risk: "low",
    input: z.object({
      ...sessionSelector,
      ...memberSelector,
      status,
      reason: z
        .string()
        .optional()
        .describe("사유(예: 수업). 빼면 상태가 그대로일 때 기존 사유를 둡니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("attendance_set"),
    examples: [
      "26-2 세미나 3회 이찬, 김용주 결석 처리",
      "세미나 3, 4회 이찬 인정결석, 사유 수업",
      "세미나 5회 9기 전원 출석",
    ],
  }),
  defineOp({
    name: "attendance.clear",
    summary: "고른 일정들에서 고른 회원들의 출결 기록을 지워, 아무 표시도 없게 합니다.",
    capability: "attendance:write",
    risk: "low",
    input: z.object({ ...sessionSelector, ...memberSelector, dry_run: dryRun }),
    rpc: rpc("attendance_clear"),
    examples: ["세미나 3회 이찬 출결 지워줘", "26-2 세미나 3, 4회 9기 출결 기록 삭제"],
  }),
] as const;
