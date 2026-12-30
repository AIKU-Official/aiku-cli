import { z } from "zod";
import { defineOp } from "../define-op";
import { dryRun, list, oneMember, rpc } from "../fields";

/** Rights apart from a position, while a generation is in office, and the root, kept until it is handed over. */
export const accessOps = [
  defineOp({
    name: "access.list",
    summary:
      "일반 학회원보다 높은 권한을 가진 회원을 조회합니다. 권한 등급(level: root, president, tech, recruiting)과 그 근거인 루트 여부(root), 현재 기수 직책(titles), 차기 기수 직책(next_titles), 이전 기수 직책(previous_titles), 별도로 배정된 권한(granted)을 포함합니다. handover_on은 차기 기수로 권한이 전환되는 날입니다. 리크루팅 페이지는 조회된 회원 전원이 이용할 수 있습니다.",
    capability: "access:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("access_list"),
    examples: ["aiku access list"],
    requests: ["지금 운영자 권한 있는 사람 누구야?", "리크루팅 담당자 누구야?", "루트가 누구야?"],
  }),
  defineOp({
    name: "access.set",
    summary:
      "직책과 별도로 회원에게 권한을 배정하거나 해제합니다. 배정된 권한은 현재 기수 동안만 유효하며, 차기 기수의 권한 전환일(generations.handover)에 자동으로 해제됩니다. 루트 권한은 roots.transfer로만 이전합니다.",
    capability: "access:write",
    risk: "low",
    input: z.object({
      members: list(
        '권한을 배정할 회원의 이름 또는 id 목록. 동명이인은 "홍길동(9)" 형식으로 지정합니다.',
      ),
      level: z
        .enum(["president", "tech", "recruiting", "none"])
        .describe(
          "president: 회장단 권한. tech: 기술학술부장 권한. recruiting: 리크루팅 권한(리크루팅 회차의 조회와 변경). none: 배정을 해제하고 직책에 따른 권한만 유지.",
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("access_set"),
    examples: [
      'aiku access set --members "홍길동" --level president',
      'aiku access set --members "홍길동, 김철수" --level recruiting',
      'aiku access set --members "홍길동" --level none',
    ],
    requests: [
      "홍길동한테 운영자 권한 줘",
      "김철수도 리크루팅 볼 수 있게 해줘",
      "홍길동 권한 회수해줘",
    ],
  }),
  defineOp({
    name: "roots.transfer",
    summary:
      "본인의 루트 권한을 다른 회원에게 이전합니다. 이전 즉시 본인은 루트 권한을 상실하고 직책 또는 배정에 따른 권한(your_level)만 유지하며, 변경 기록에서 되돌릴 수 없습니다. 로그인 계정이 연결된 회원에게만 이전할 수 있습니다. 먼저 dry_run으로 대상을 제시하고, 사용자가 명시적으로 동의했을 때만 실행해야 합니다.",
    capability: "roots:write",
    risk: "high",
    input: z.object({
      member: oneMember.describe(
        '루트 권한을 이전받을 회원의 이름 또는 id. 동명이인은 "홍길동(9)" 형식으로 지정합니다.',
      ),
      dry_run: dryRun,
    }),
    rpc: rpc("roots_transfer"),
    examples: ['aiku roots transfer --member "홍길동(9)" --dry-run'],
    requests: ["루트 권한을 홍길동에게 넘겨줘"],
  }),
] as const;
