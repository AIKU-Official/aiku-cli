import { z } from "zod";
import { defineOp } from "../define-op";
import { dryRun, oneMember, rpc } from "../fields";

const request = z
  .string()
  .min(1)
  .describe("가입 요청의 id 또는 신청한 이름. signups_list로 조회합니다.");

/** Sign-ups whose name, generation and student ID did not match the roster, which wait for an officer. */
export const signupOps = [
  defineOp({
    name: "signups.list",
    summary:
      "명단과 자동으로 일치하지 않아 승인을 기다리는 가입 요청을 조회합니다. 신청한 이름과 기수, 로그인 계정, 시도 횟수, 이름이 같은 학회원(candidates)을 포함합니다.",
    capability: "signup_requests:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("signups_list"),
    examples: ["aiku signups list"],
    requests: ["가입 승인 기다리는 사람 있어?"],
  }),
  defineOp({
    name: "signups.approve",
    summary:
      "가입 요청을 승인하여 로그인 계정을 학회원과 연결합니다. 본인 확인을 마친 요청만 승인해야 합니다. 루트의 로그인 계정은 루트만 연결할 수 있습니다.",
    capability: "signup_requests:write",
    risk: "low",
    input: z.object({
      request,
      member: oneMember
        .optional()
        .describe(
          '연결할 학회원의 이름 또는 id. 동명이인은 "홍길동(7)" 형식으로 지정합니다. 생략 시 신청한 이름과 기수가 같은 학회원.',
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("signups_approve"),
    examples: [
      'aiku signups approve --request "홍길동"',
      'aiku signups approve --request <request-id> --member "홍길동(7)"',
    ],
    requests: ["홍길동 가입 요청 승인해줘"],
  }),
  defineOp({
    name: "signups.reject",
    summary:
      "가입 요청을 거절하여 삭제합니다. AIKU 아이디로 가입한 요청은 로그인 계정도 함께 삭제되며, 거절은 되돌릴 수 없습니다. 먼저 dry_run으로 대상을 제시하고, 사용자가 명시적으로 동의했을 때만 실행해야 합니다.",
    capability: "signup_requests:write",
    risk: "high",
    input: z.object({ request, dry_run: dryRun }),
    rpc: rpc("signups_reject"),
    examples: ['aiku signups reject --request "홍길동" --dry-run'],
    requests: ["모르는 사람 가입 요청 거절해줘"],
  }),
] as const;
