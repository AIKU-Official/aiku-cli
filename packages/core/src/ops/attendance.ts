import { z } from "zod";
import { defineOp } from "../define-op";
import { generation, kind, member, number, rpc, season } from "../fields";

/** Attendance at sessions, which points are partly counted from. */
export const attendanceOps = [
  defineOp({
    name: "attendance.get",
    summary:
      "회원 한 명의 활동 점수 집계 기간 출결(member) 또는 일정 하나의 전체 출결(session, 또는 season, kind, number)을 조회합니다. 일정을 지정하면 출석부 기록 여부(taken)와 미기록 대상자(unmarked)를 함께 반환합니다.",
    capability: "attendance:read",
    risk: "read",
    input: z.object({
      member: member.optional(),
      generation,
      session: z.uuid().optional().describe("일정 id. sessions_list로 조회합니다."),
      season,
      kind,
      number,
    }),
    rpc: rpc("attendance_get"),
    examples: [
      'aiku attendance get --member "홍길동"',
      "aiku attendance get --season 26-2 --kind seminar --number 12",
    ],
    requests: ["홍길동 이번 학기 출결", "26-2 세미나 12회 결석자"],
  }),
] as const;
