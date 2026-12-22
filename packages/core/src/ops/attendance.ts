import { z } from "zod";
import { defineOp } from "../define-op";
import { generation, kind, member, number, rpc, season } from "../fields";

/** Attendance at sessions, which points are partly counted from. */
export const attendanceOps = [
  defineOp({
    name: "attendance.get",
    summary:
      "한 회원의 활동 점수 기간 출결을 보거나(member), 한 일정의 전원 출결을 봅니다(session id, 또는 season·kind·number).",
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
] as const;
