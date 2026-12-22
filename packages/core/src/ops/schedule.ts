import { z } from "zod";
import { defineOp } from "../define-op";
import { date, dryRun, guests, list, rpc, season } from "../fields";

/**
 * A program's schedule (일정표) in one season: which numbered session is on which
 * day and who presents. It is not a table of its own but the sessions, talks and
 * presenters seen together, so what schedule.set writes is what the program's
 * page, its cards and the calendar show. schedule.get answers `rows` in the shape
 * schedule.set takes, so an agent reads, edits and writes the same thing.
 */

const program = z
  .string()
  .min(1)
  .describe("프로그램 이름이나 코드: 세미나, 주니어 모멘텀, 시니어 모멘텀, DeepIntoDeep.");

/** One row: a session, or one track of it. */
const row = z.object({
  number: z.number().int().positive().describe("회차. 12회면 12."),
  date: date
    .optional()
    .describe("그 회차의 날짜, 2027-03-04처럼. 없던 회차는 이 날짜에 새로 만듭니다."),
  note: z.string().optional().describe('회차에 붙일 메모(예: 뒤풀이). ""이면 지웁니다.'),
  track: z
    .string()
    .min(1)
    .optional()
    .describe(
      "트랙 이름이나 줄임말(예: CV). 트랙이 있는 시즌에서는 트랙마다 한 줄씩 줍니다. 적지 않은 트랙은 그대로 둡니다.",
    ),
  speakers: z
    .union([z.array(z.string().min(1)), z.string()])
    .optional()
    .describe(
      '발표 순서대로 회원 이름 목록. 이 자리의 발표자 전체가 이대로 됩니다. 빈 목록 []이면 비우고, 빼면 지금 발표자를 그대로 둡니다. 같은 이름이 여럿이면 "이찬(7)".',
    ),
  guests: guests.optional(),
});

export const scheduleOps = [
  defineOp({
    name: "schedule.get",
    summary:
      "세미나나 모멘텀의 한 시즌 일정표를 봅니다: 회차마다 날짜, 트랙, 발표자. 아직 발표가 없는 회원(without_talk, 등급별)도 알려 주어 순서를 짤 때 씁니다. rows는 고쳐서 schedule_set에 그대로 넣을 수 있습니다.",
    capability: "sessions:read",
    risk: "read",
    input: z.object({
      season: season.describe(
        "시즌: 26-2, 27-겨울. 빼면 그 프로그램의 가장 최근 시즌(사이트에서 먼저 열리는 시즌).",
      ),
      kind: program,
    }),
    rpc: rpc("schedule_get"),
    examples: [
      "26-2 세미나 일정표 보여줘",
      "세미나 누가 언제 발표야?",
      "아직 발표 배정 안 된 시니어 누구야?",
    ],
  }),
  defineOp({
    name: "schedule.set",
    summary:
      "한 시즌의 일정표를 표째로 씁니다: 회차마다 날짜와 발표자를 한 번에. 없던 회차는 만들고, 있던 회차는 날짜를 옮기고, 발표자마다 빈 발표를 하나씩 만들어 발표자가 사이트에서 채우게 합니다. 계속 발표하는 사람의 제목과 자료는 그대로 두고, 다른 회차로 간 사람의 발표는 내용째 따라갑니다. 적지 않은 회차는 건드리지 않습니다. 모멘텀은 tracks로 그 시즌의 트랙도 정합니다.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      season: z
        .string()
        .min(1)
        .describe("일정표의 시즌: 27-1, 27-겨울. 없던 시즌이면 날짜에 맞춰 만듭니다."),
      kind: program,
      tracks: list(
        "이 시즌의 트랙 전체를 순서대로(분야 태그 이름이나 줄임말: CV, NLP, RL). 모멘텀에만 씁니다. 빼면 지금 트랙 그대로.",
      ).optional(),
      rows: z
        .union([z.array(row).min(1), z.string().min(1)])
        .optional()
        .describe(
          '회차별 줄. 목록 [{"number": 1, "date": "2027-03-04", "speakers": ["이찬", "김용주"]}], 또는 표로 적은 글 "1회 2027-03-04 | 이찬, 김용주; 2회 2027-03-11 | 박서연". 트랙이 있으면 "1회 2027-01-14 | CV: 이찬 | NLP: 박서연". 글에서 "2회 |"처럼 칸을 비우면 발표자를 비웁니다.',
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("schedule_set"),
    examples: [
      "27-1 세미나 일정표 짜줘: 1회 3/4 이찬, 김용주, 2회 3/11 박서연, 양수혁",
      "27-겨울 시니어 모멘텀은 CV, NLP 트랙으로 1월 14일부터 이 순서대로 넣어줘",
      "세미나 5회 발표자를 신채민, 이언호로 바꿔줘",
    ],
  }),
  defineOp({
    name: "talks.move",
    summary:
      "발표 순서를 바꿉니다: 한 발표를 다른 회차로 옮기거나(to), 두 발표자의 자리를 맞바꿉니다(swap_with). 제목과 발표자료도 함께 갑니다. 이미 리뷰가 달린(끝난) 발표는 옮기지 않습니다.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      season,
      kind: program.optional(),
      speaker: z
        .string()
        .min(1)
        .optional()
        .describe("옮길 발표의 발표자 이름. season·kind와 함께 씁니다."),
      number: z
        .number()
        .int()
        .positive()
        .optional()
        .describe("그 발표자가 이 시즌에 여러 번 발표하면, 옮길 발표의 지금 회차."),
      talk: z
        .uuid()
        .optional()
        .describe("발표 id(talks_list). 주면 season·kind·speaker·number는 쓰지 않습니다."),
      to: z
        .number()
        .int()
        .positive()
        .optional()
        .describe("옮길 회차. swap_with와 함께 주면 상대 발표의 지금 회차."),
      swap_with: z.string().min(1).optional().describe("자리를 맞바꿀 발표자 이름."),
      dry_run: dryRun,
    }),
    rpc: rpc("talks_move"),
    examples: ["세미나 이찬이랑 김용주 발표 순서 바꿔줘", "27-1 세미나 박서연 발표 5회로 옮겨줘"],
  }),
] as const;
