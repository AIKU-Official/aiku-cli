import { z } from "zod";
import { defineOp } from "../define-op";
import { dryRun, list, oneMember, rpc } from "../fields";

/** What access.set gives. The root's right is handed over by the root alone. */
const givenLevel = z.enum(["external", "general", "tech", "president", "recruiting"]);

/**
 * The six rights, by which every access is decided, never by a position or a grade:
 * one for each member. external and general stay until they are changed; recruiting,
 * tech and president are for one generation's term; the root's until it is handed over.
 */
export const accessOps = [
  defineOp({
    name: "access.list",
    summary:
      "회원의 권한을 조회합니다. 사이트와 CLI, MCP의 모든 접근은 직책이나 등급이 아니라 이 권한으로 결정됩니다. 권한은 external(외부), general(일반), tech(기학부장), president(회장단), recruiting(리크루팅), root(루트)입니다. 인자를 생략하면 일반보다 높은 권한을 가진 회원만 조회합니다. counts는 권한별 인원, level은 현재 권한, next_level은 권한 전환일(handover_on)부터 적용되도록 차기 기수에 미리 배정된 권한, titles는 현재 기수의 직책입니다.",
    capability: "access:read",
    risk: "read",
    input: z.object({
      level: z
        .enum([...givenLevel.options, "root"])
        .optional()
        .describe(
          "해당 권한을 가진 회원만 조회합니다: external(외부), general(일반), tech(기학부장), president(회장단), recruiting(리크루팅), root(루트). all과 함께 지정할 수 없습니다.",
        ),
      all: z.boolean().optional().describe("외부와 일반을 포함한 회원 전원의 권한을 조회합니다."),
    }),
    rpc: rpc("access_list"),
    examples: ["aiku access list", "aiku access list --level general", "aiku access list --all"],
    requests: [
      "지금 회장단 권한 있는 사람 누구야?",
      "리크루팅 담당자 누구야?",
      "루트가 누구야?",
      "외부 권한인 사람 목록 보여줘",
    ],
  }),
  defineOp({
    name: "access.set",
    summary:
      "회원의 권한을 변경합니다. 외부와 일반은 다시 변경할 때까지 유지됩니다. 기학부장, 회장단, 리크루팅은 현재 기수의 재임 기간에만 유효하고 차기 기수의 권한 전환일(generations.handover)에 자동으로 해제되며, 이후에는 외부 또는 일반 권한이 적용됩니다. 외부 또는 일반으로 변경하면 차기 기수에 미리 배정된 권한도 함께 해제됩니다. 직책은 변경되지 않습니다. 루트 권한은 roots.transfer로만 이전합니다. 실행하는 회원의 권한이 변경되면 your_access로 반환합니다.",
    capability: "access:write",
    risk: "low",
    input: z.object({
      members: list(
        '권한을 변경할 회원의 이름 또는 id 목록. 동명이인은 "홍길동(9)" 형식으로 지정합니다.',
      ),
      level: givenLevel.describe(
        "external: 외부. 대외용 홈페이지와 본인 계정, 프로필만 이용하며 CLI와 MCP는 이용할 수 없습니다. general: 일반. Dashboard, 프로젝트, CLI와 MCP를 이용합니다. tech: 기학부장. 개인 기록 접근과 명단 변경을 제외한 전체 권한. president: 회장단. 루트 전용 기능을 제외한 전체 권한. recruiting: 리크루팅. 일반 권한과 리크루팅 회차의 조회와 변경.",
      ),
      dry_run: dryRun,
    }),
    rpc: rpc("access_set"),
    examples: [
      'aiku access set --members "홍길동" --level president',
      'aiku access set --members "홍길동, 김철수" --level recruiting',
      'aiku access set --members "홍길동" --level general',
    ],
    requests: [
      "홍길동한테 회장단 권한 줘",
      "김철수도 리크루팅 볼 수 있게 해줘",
      "홍길동 권한 일반으로 되돌려줘",
      "이영희는 외부 권한으로 바꿔줘",
    ],
  }),
  defineOp({
    name: "roots.transfer",
    summary:
      "본인의 루트 권한을 다른 회원에게 이전합니다. 이전 즉시 본인은 루트 권한을 상실하고 본인에게 배정된 다른 권한(your_level)만 유지하며, 변경 기록에서 되돌릴 수 없습니다. 로그인 계정이 연결된 회원에게만 이전할 수 있습니다. 먼저 dry_run으로 대상을 제시하고, 사용자가 명시적으로 동의했을 때만 실행해야 합니다.",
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
