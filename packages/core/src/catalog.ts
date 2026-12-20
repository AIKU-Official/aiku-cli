import { z } from "zod";
import { defineCatalog, defineOp } from "./define-op";
import type { Database } from "./ops.types";

/**
 * The database function an operation runs. ops.types.ts is generated from the
 * database (`pnpm db:types:ops` in aiku-page), so a name the ops schema lacks does
 * not compile.
 */
const rpc = <Name extends keyof Database["ops"]["Functions"]>(name: Name): Name => name;

const season = z
  .string()
  .min(1)
  .optional()
  .describe("시즌: 26-1, 26-여름, 26-2, 26-겨울 (26-S, 2026-W도 됩니다). 빼면 오늘이 속한 시즌.");
const member = z
  .string()
  .min(1)
  .describe("회원 이름 또는 id. 같은 이름이 여럿이면 generation을 함께 주세요.");
const generation = z.number().int().positive().optional().describe("가입 기수 번호. 8기면 8.");
const kind = z
  .string()
  .min(1)
  .optional()
  .describe("일정 종류의 이름이나 코드(예: 세미나). sessions_list 결과의 kind_label과 같습니다.");
const number = z.number().int().positive().optional().describe("회차. 12회면 12.");

/**
 * Every operation an agent or the aiku command can run. Each has one function in
 * aiku-page's ops schema with the same name as its tool (members_find), which checks
 * the actor's permission again and answers in JSON.
 */
export const catalog = defineCatalog([
  defineOp({
    name: "seasons.resolve",
    summary: "시즌의 기간과, 그 시즌이 함께 세는 상벌점 기간을 알려 줍니다.",
    capability: "seasons:read",
    risk: "read",
    input: z.object({ season }),
    rpc: rpc("seasons_resolve"),
    examples: ["이번 시즌은 언제까지야?", "26-여름은 어느 상벌점 기간에 들어가?"],
  }),
  defineOp({
    name: "members.find",
    summary: "이름 일부로 회원을 찾습니다. 다른 도구에 넘길 회원을 고를 때 씁니다.",
    capability: "members:read",
    risk: "read",
    input: z.object({
      query: z.string().min(1).describe("이름이나 이름의 일부."),
      generation,
    }),
    rpc: rpc("members_find"),
    examples: ["김씨 성 가진 8기 찾아줘"],
  }),
  defineOp({
    name: "members.get",
    summary: "회원 한 명의 기수, 학과, 등급, 직책, 계정 연결 여부, 참여 프로젝트를 봅니다.",
    capability: "members:read",
    risk: "read",
    input: z.object({ member, generation }),
    rpc: rpc("members_get"),
    examples: ["홍길동 정보 보여줘"],
  }),
  defineOp({
    name: "members.roster",
    summary: "명단을 기수와 등급으로 거릅니다. OB는 include_ob를 켜거나 OB 등급을 주면 나옵니다.",
    capability: "members:read",
    risk: "read",
    input: z.object({
      generation,
      grade: z
        .string()
        .min(1)
        .optional()
        .describe("등급 코드(예: junior). 틀리면 받는 값을 알려 줍니다."),
      include_ob: z.boolean().optional().describe("OB도 넣을지. 기본은 빼기."),
    }),
    rpc: rpc("members_roster"),
    examples: ["8기 명단", "지금 활동하는 시니어 몇 명이야?"],
  }),
  defineOp({
    name: "sessions.list",
    summary: "시즌의 일정(세션, 행사, 학사일정, 공지)을 날짜순으로 보고, 출결 집계도 함께 봅니다.",
    capability: "sessions:read",
    risk: "read",
    input: z.object({ season, kind, number }),
    rpc: rpc("sessions_list"),
    examples: ["이번 시즌 세미나 일정", "26-여름 DeepIntoDeep 출결 현황"],
  }),
  defineOp({
    name: "attendance.get",
    summary:
      "한 회원의 상벌점 기간 출결을 보거나(member), 한 일정의 전원 출결을 봅니다(session id, 또는 season·kind·number).",
    capability: "attendance:read",
    risk: "read",
    input: z.object({
      member: member.optional(),
      generation,
      session: z.uuid().optional().describe("일정 id. sessions_list에서 얻습니다."),
      season,
      kind,
      number,
    }),
    rpc: rpc("attendance_get"),
    examples: ["홍길동 이번 학기 출결", "26-2 세미나 12회 결석자"],
  }),
  defineOp({
    name: "points.summary",
    summary: "한 회원의 상벌점 기간 합계와 내역, 재이수 기준에 해당하는지를 봅니다.",
    capability: "points:read",
    risk: "read",
    input: z.object({ member, generation, season }),
    rpc: rpc("points_summary"),
    examples: ["홍길동 상벌점 몇 점이야?"],
  }),
  defineOp({
    name: "points.at_risk",
    summary:
      "상벌점 합계가 재이수 기준 이하인 회원 명단을 뽑습니다. within을 주면 기준에 가까운 회원도 넣고, kind를 주면 그 일정에 나오는 회원만 그 일정의 출결과 함께 봅니다.",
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
    name: "projects.list",
    summary: "프로젝트를 시즌, 제목 일부, 수상 여부로 찾습니다.",
    capability: "projects:read",
    risk: "read",
    input: z.object({
      season: z.string().min(1).optional().describe("시즌. 빼면 모든 시즌."),
      query: z.string().min(1).optional().describe("제목의 일부."),
      awarded: z.boolean().optional().describe("수상한 프로젝트만."),
    }),
    rpc: rpc("projects_list"),
    examples: ["25-2 우수 프로젝트", "LLM 들어간 프로젝트"],
  }),
  defineOp({
    name: "projects.get",
    summary: "프로젝트 하나의 소개, 참여자, 태그, 링크를 봅니다.",
    capability: "projects:read",
    risk: "read",
    input: z.object({ project: z.uuid().describe("프로젝트 id. projects_list에서 얻습니다.") }),
    rpc: rpc("projects_get"),
  }),
  defineOp({
    name: "recruitment.current",
    summary: "지금 안내 중이거나 다음에 안내할 모집 회차의 날짜와 지원 링크를 봅니다.",
    capability: "recruitments:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("recruitment_current"),
    examples: ["다음 기수 모집 언제 마감이야?"],
  }),
  defineOp({
    name: "history.list",
    summary: "관리 화면에서 최근에 저장하거나 되돌린 변경을 요약해 봅니다.",
    capability: "history:read",
    risk: "read",
    input: z.object({
      limit: z.number().int().min(1).max(100).optional().describe("몇 건까지. 기본 20."),
    }),
    rpc: rpc("history_list"),
    examples: ["최근에 누가 뭘 고쳤어?"],
  }),
]);
