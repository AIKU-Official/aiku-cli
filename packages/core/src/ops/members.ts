import { z } from "zod";
import { defineOp } from "../define-op";
import { generation, member, rpc } from "../fields";

/** The roster: finding members and reading one. */
export const membersOps = [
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
] as const;
