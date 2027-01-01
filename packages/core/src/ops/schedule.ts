import { z } from "zod";
import { defineOp } from "../define-op";
import { date, dryRun, guests, list, PROGRAMS, replacement, rpc, season } from "../fields";

/**
 * A program's schedule (일정표) in one season: which numbered session is on which
 * day and who presents. It is not a table of its own but the sessions, talks and
 * presenters seen together, so what schedule.set writes is what the program's
 * page, its cards and the calendar show. schedule.get answers `rows` in the shape
 * schedule.set takes, so an agent reads, edits and writes the same thing.
 */

const program = z.string().min(1).describe(`프로그램의 코드: ${PROGRAMS}.`);

const time = z.string().regex(/^([01]\d|2[0-3]):[0-5]\d$/);

/** One row: a session, or one track of it. */
const row = z.object({
  number: z.number().int().positive().describe("회차 번호. 예: 12."),
  date: date
    .optional()
    .describe("해당 회차의 날짜(YYYY-MM-DD). 존재하지 않는 회차는 이 날짜로 생성합니다."),
  note: z.string().optional().describe('회차의 비고. 예: "뒤풀이". ""을 지정하면 삭제합니다.'),
  track: z
    .string()
    .min(1)
    .optional()
    .describe(
      "트랙의 약어: cv, nlp, rl. 트랙이 있는 시즌은 트랙마다 한 행을 지정합니다. 명시하지 않은 트랙은 변경하지 않습니다.",
    ),
  speakers: z
    .union([z.array(z.string().min(1)), z.string()])
    .optional()
    .describe(
      '발표 순서대로 나열한 회원 이름 목록. 기존 발표자 전체를 대체합니다. 빈 목록 []은 발표자를 비우고, 생략 시 변경하지 않습니다. 동명이인은 "홍길동(7)" 형식으로 지정합니다.',
    ),
  guests: guests.optional(),
});

export const scheduleOps = [
  defineOp({
    name: "schedule.get",
    summary:
      "프로그램의 시즌 일정표(회차별 날짜, 트랙, 발표자)를 조회합니다. 발표가 배정되지 않은 회원을 등급별로 함께 반환합니다(without_talk). rows는 수정하여 schedule_set에 그대로 전달할 수 있습니다.",
    capability: "sessions:read",
    risk: "read",
    input: z.object({
      season: season.describe("시즌: 26-2, 27-winter. 생략 시 해당 프로그램의 최신 시즌."),
      kind: program,
    }),
    rpc: rpc("schedule_get"),
    examples: [
      "aiku schedule get --kind seminar --season 26-2",
      "aiku schedule get --kind momentum",
    ],
    requests: [
      "26-2 세미나 일정표 보여줘",
      "세미나 누가 언제 발표야?",
      "아직 발표 배정 안 된 시니어 누구야?",
    ],
  }),
  defineOp({
    name: "schedule.set",
    summary:
      "시즌의 일정표(회차별 날짜와 발표자)를 일괄 저장합니다. 존재하지 않는 회차는 생성하고 기존 회차는 날짜를 변경합니다. 발표자마다 빈 발표를 생성하며, 내용은 발표자가 사이트에서 등록합니다. 유지되는 발표자의 제목과 자료는 변경하지 않고, 회차가 변경된 발표자의 발표는 내용과 함께 이동합니다. 명시하지 않은 회차는 변경하지 않습니다. momentum은 tracks로 시즌의 트랙을 지정합니다.",
    capability: "sessions:write",
    risk: "low",
    destructive: true,
    input: z.object({
      season: z
        .string()
        .min(1)
        .describe("일정표의 시즌: 27-1, 27-winter. 존재하지 않는 시즌은 날짜에 맞춰 생성합니다."),
      kind: program,
      tracks: replacement(
        "시즌의 전체 트랙을 순서대로 나열한 약어 목록: cv, nlp, rl. momentum에만 지정합니다. 생략 시 변경하지 않으며, 빈 목록 []은 모두 제거합니다. 제외한 트랙에 발표가 있으면 거부합니다.",
      ).optional(),
      rows: z
        .union([z.array(row).min(1), z.string().min(1)])
        .optional()
        .describe(
          '회차별 행. 배열 [{"number": 1, "date": "2027-03-04", "speakers": ["홍길동", "김철수"]}] 또는 텍스트 "1 2027-03-04 | 홍길동, 김철수; 2 2027-03-11 | 이영희". 트랙이 있는 시즌은 "1 2027-01-14 | cv: 홍길동 | nlp: 이영희". 텍스트에서 "2 |"와 같이 열을 비우면 발표자를 비웁니다.',
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("schedule_set"),
    examples: [
      'aiku schedule set --kind seminar --season 27-1 --rows "1 2027-03-04 | 홍길동, 김철수; 2 2027-03-11 | 이영희"',
      'aiku schedule set --kind momentum --season 27-winter --tracks cv,nlp --rows "1 2027-01-14 | cv: 홍길동 | nlp: 이영희"',
    ],
    requests: [
      "27-1 세미나 일정표 짜줘: 1회 3/4 홍길동, 김철수, 2회 3/11 이영희, 박민수",
      "27-겨울 시니어 모멘텀은 CV, NLP 트랙으로 1월 14일부터 이 순서대로 넣어줘",
      "세미나 5회 발표자를 홍길동, 이영희로 바꿔줘",
    ],
  }),
  defineOp({
    name: "schedule.meetings_get",
    summary:
      "프로그램별 정기 요일과 시각을 방학(vacation)과 학기(term)로 구분하여 조회합니다. 사이트의 활동 안내와 기수 전환의 일정 초안이 이 값을 사용합니다. days가 비어 있으면 해당 기간에 진행하지 않는 프로그램입니다.",
    capability: "sessions:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("schedule_meetings_get"),
    examples: ["aiku schedule meetings-get"],
    requests: ["세미나 무슨 요일 몇 시야?", "학기 중 정기 활동 시간 알려줘"],
  }),
  defineOp({
    name: "schedule.meetings_set",
    summary:
      "프로그램 하나의 정기 요일과 시각을 변경합니다. 방학(vacation)과 학기(term)를 따로 지정합니다. days는 전체를 대체하며, 생략한 항목은 변경하지 않습니다. 사이트의 활동 안내에 즉시 반영되며, 이미 등록된 회차의 날짜는 변경하지 않습니다.",
    capability: "sessions:write",
    risk: "low",
    destructive: true,
    input: z.object({
      kind: program,
      period: z.enum(["vacation", "term"]).describe("기간: vacation(방학), term(학기)."),
      days: replacement(
        "전체 요일 목록: monday, tuesday, wednesday, thursday, friday, saturday, sunday. 빈 목록 []을 지정하면 해당 기간에 진행하지 않습니다.",
      ).optional(),
      from: time.optional().describe("시작 시각(HH:MM). 예: 19:00."),
      to: time.optional().describe("종료 시각(HH:MM). 예: 21:00."),
      dry_run: dryRun,
    }),
    rpc: rpc("schedule_meetings_set"),
    examples: [
      "aiku schedule meetings-set --kind seminar --period term --days wednesday --from 19:00 --to 21:00",
    ],
    requests: ["학기 중 세미나를 수요일 7시로 바꿔줘"],
  }),
  defineOp({
    name: "talks.move",
    summary:
      "발표 하나를 다른 회차로 이동하거나(to) 두 발표자의 순서를 교환합니다(swap_with). 제목과 발표자료도 함께 이동합니다.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      season,
      kind: program.optional(),
      speaker: z
        .string()
        .min(1)
        .optional()
        .describe("이동할 발표의 발표자 이름. season, kind와 함께 지정합니다."),
      number: z
        .number()
        .int()
        .positive()
        .optional()
        .describe("이동할 발표의 현재 회차. 발표자가 시즌에 여러 번 발표하는 경우 지정합니다."),
      talk: z
        .uuid()
        .optional()
        .describe(
          "발표 id. talks_list로 조회합니다. season, kind, speaker, number와 함께 사용할 수 없습니다.",
        ),
      to: z
        .number()
        .int()
        .positive()
        .optional()
        .describe("이동할 회차. swap_with와 함께 지정하면 상대 발표의 현재 회차를 의미합니다."),
      swap_with: z.string().min(1).optional().describe("순서를 교환할 발표자 이름."),
      dry_run: dryRun,
    }),
    rpc: rpc("talks_move"),
    examples: [
      'aiku talks move --kind seminar --season 27-1 --speaker "홍길동" --swap-with "김철수"',
      'aiku talks move --kind seminar --season 27-1 --speaker "이영희" --to 5',
    ],
    requests: ["세미나 홍길동이랑 김철수 발표 순서 바꿔줘", "27-1 세미나 이영희 발표 5회로 옮겨줘"],
  }),
] as const;
