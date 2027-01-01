import { z } from "zod";
import { defineOp } from "../define-op";
import { generation, grade, member, rpc } from "../fields";

/** The roster: finding members and reading one. */
export const membersOps = [
  defineOp({
    name: "members.find",
    summary: "이름의 일부로 회원을 검색합니다. 다른 연산에 지정할 회원을 확인할 때 사용합니다.",
    capability: "members:read",
    risk: "read",
    input: z.object({
      query: z.string().min(1).describe("이름 또는 이름의 일부."),
      generation,
    }),
    rpc: rpc("members_find"),
    examples: ['aiku members find --query "홍"', 'aiku members find --query "김" --generation 8'],
    requests: ["김씨 성 가진 8기 찾아줘"],
  }),
  defineOp({
    name: "members.get",
    summary:
      "회원 한 명의 기수, 학과, 등급, 기수별 직책, 계정 연결 여부, 참여 프로젝트를 조회합니다.",
    capability: "members:read",
    risk: "read",
    input: z.object({ member, generation }),
    rpc: rpc("members_get"),
    examples: ['aiku members get --member "홍길동" --generation 8'],
    requests: ["홍길동 정보 보여줘"],
  }),
  defineOp({
    name: "members.roster",
    summary:
      "명단을 기수와 등급으로 조회합니다. OB는 include_ob 또는 grade ob를 지정한 경우에만 포함합니다.",
    capability: "members:read",
    risk: "read",
    input: z.object({
      generation,
      grade: grade.optional(),
      include_ob: z.boolean().optional().describe("OB 포함 여부. 기본값 false."),
    }),
    rpc: rpc("members_roster"),
    examples: ["aiku members roster --generation 8", "aiku members roster --grade senior"],
    requests: ["8기 명단", "지금 활동하는 시니어 몇 명이야?"],
  }),
] as const;
