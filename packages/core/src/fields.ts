import { z } from "zod";
import type { Database } from "./ops.types";

/**
 * The argument fragments operations share, so one idea is asked for in one way
 * everywhere: a season, a member, a set of members, a dry run.
 */

/**
 * The database function an operation runs. ops.types.ts is generated from the
 * database (`pnpm db:types:ops` in aiku-page), so a name the ops schema lacks does
 * not compile.
 */
export const rpc = <Name extends keyof Database["ops"]["Functions"]>(name: Name): Name => name;

export const season = z
  .string()
  .min(1)
  .optional()
  .describe("시즌: 26-1, 26-여름, 26-2, 26-겨울 (26-S, 2026-W도 됩니다). 빼면 오늘이 속한 시즌.");
export const member = z
  .string()
  .min(1)
  .describe("회원 이름 또는 id. 같은 이름이 여럿이면 generation을 함께 주세요.");
export const generation = z
  .number()
  .int()
  .positive()
  .optional()
  .describe("가입 기수 번호. 8기면 8.");
export const kind = z
  .string()
  .min(1)
  .optional()
  .describe("일정 종류의 이름이나 코드(예: 세미나). sessions_list 결과의 kind_label과 같습니다.");
export const number = z.number().int().positive().optional().describe("회차. 12회면 12.");
export const date = z
  .string()
  .regex(/^\d{4}-\d{2}-\d{2}$/)
  .describe("날짜, 2026-12-22처럼.");

/** A list typed as a JSON array or as one string split by commas ("이찬, 김용주"). */
export const list = (description: string) =>
  z.union([z.array(z.string().min(1)).min(1), z.string().min(1)]).describe(description);

/**
 * People who are not on the roster (participants from other societies, members
 * who withdrew), kept as plain names. A name in a members list must be a roster
 * member, so a typo is refused rather than becoming a stranger.
 */
export const guests = list(
  "명단에 없는 사람(다른 학회 참가자, 탈회한 사람)의 이름 목록. 회원과 이어지지 않고 이름으로만 남습니다.",
);

/**
 * A set of members, as SQL's WHERE: names or ids, or filters. The database
 * (ops.select_members) reads exactly these keys, refuses names with filters, and
 * refuses an empty choice, so a command never reaches everyone by accident.
 */
export const memberSelector = {
  members: list(
    '회원 목록: 이름이나 id. 같은 이름이 여럿이면 "이찬(7)"처럼 기수를 붙입니다. generation·grade·all과 함께 쓰지 않습니다.',
  ).optional(),
  generation: z
    .number()
    .int()
    .positive()
    .optional()
    .describe("이 기수 전원. members 대신 씁니다. 8기면 8."),
  grade: z
    .string()
    .min(1)
    .optional()
    .describe("이 등급 전원: 주니어, 시니어, 활동OB, OB (junior, senior, active_ob, ob도 됩니다)."),
  include_ob: z
    .boolean()
    .optional()
    .describe("generation이나 all로 고를 때 OB도 넣을지. 기본은 빼기."),
  all: z.boolean().optional().describe("활동 중인 회원 전원. 정말 모두일 때만 true."),
};

/** Every write takes it: the plan comes back and nothing is kept. */
export const dryRun = z
  .boolean()
  .optional()
  .describe(
    "true면 바뀔 내용만 보여 주고 아무것도 저장하지 않습니다. 쓰기 전에 먼저 이렇게 실행해 계획을 보여 주세요.",
  );

/**
 * One file to upload: its name (with the extension) and size. A dry run answers
 * with where to PUT it; the real run sends the same item with the `path` the
 * dry run gave, once the file is up.
 */
export const uploadItem = (description: string) =>
  z
    .object({
      name: z.string().min(1).describe("파일 이름, 확장자까지. 예: slides.pdf."),
      bytes: z.number().int().positive().describe("파일 크기(바이트)."),
      path: z
        .string()
        .min(1)
        .optional()
        .describe("dry run이 준 path. 파일을 올린 뒤 실제로 저장할 때만 넣습니다."),
    })
    .describe(description);
