import { z } from "zod";
import { defineOp } from "../define-op";
import { date, kind, number, program, rpc, season } from "../fields";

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
  defineOp({
    name: "calendar.list",
    summary:
      "AIKU의 전체 일정을 기간으로 조회합니다. 정기 활동, 행사, 공휴일, 학사일정, 공지와 AIKUTHON의 대회일 및 참가 신청 기간을 날짜순으로 반환하며, Dashboard의 캘린더와 캘린더 구독이 조회하는 일정과 동일합니다. 한 시즌의 회차와 출결 집계는 sessions.list로 조회합니다.",
    capability: "sessions:read",
    risk: "read",
    input: z.object({
      from: date.optional().describe("조회 시작일(YYYY-MM-DD). 생략 시 오늘."),
      to: date.optional().describe("조회 종료일(YYYY-MM-DD). 생략 시 시작일부터 한 달."),
    }),
    rpc: rpc("calendar_list"),
    examples: ["aiku calendar list", "aiku calendar list --from 2027-01-12 --to 2027-02-28"],
    requests: [
      "다음 달 AIKU 일정 알려줘",
      "1월부터 2월까지 전체 일정",
      "이번 달에 공휴일이랑 겹치는 활동 있어?",
    ],
  }),
] as const;
