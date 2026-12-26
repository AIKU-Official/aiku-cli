import { z } from "zod";
import { defineOp } from "../define-op";
import { kind, number, program, rpc, season } from "../fields";

/** AIKU's calendar: sessions, events, the university's dates, notices. */
export const sessionsOps = [
  defineOp({
    name: "sessions.list",
    summary:
      "시즌의 일정(세션, 행사, 학사일정, 공지)을 날짜순으로 조회합니다. 출결 집계를 포함합니다. program은 프로그램 전체를, kind는 그 안의 종류 하나를 지정합니다.",
    capability: "sessions:read",
    risk: "read",
    input: z.object({ season, program, kind, number }),
    rpc: rpc("sessions_list"),
    examples: [
      "aiku sessions list --kind seminar",
      "aiku sessions list --season 26-summer --kind deepintodeep",
      "aiku sessions list --season 26-summer --program networkingday",
    ],
    requests: ["이번 시즌 세미나 일정", "26-여름 DeepIntoDeep 출결 현황"],
  }),
] as const;
