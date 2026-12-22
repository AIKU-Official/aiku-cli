import { z } from "zod";
import { defineOp } from "../define-op";
import { dryRun, grade, list, memberSelector, positionTitle, rpc } from "../fields";

/**
 * One member named for a position: a name, or a name with the joining
 * generation ("홍길동(7)") when several share it, or an id. Here `generation` is
 * the position's generation, so it cannot tell namesakes apart.
 */
const positionMember = z
  .string()
  .min(1)
  .describe('회원 이름 또는 id. 동명이인은 "홍길동(7)" 형식으로 가입 기수를 지정합니다.');

const positionGeneration = z
  .number()
  .int()
  .min(0)
  .optional()
  .describe("직책의 기수 번호. 생략 시 최신 기수.");

/**
 * Writing the roster: members, their positions, generations. Members are chosen
 * as SQL's WHERE (the member selector) and changed with set_* arguments, so one
 * command changes many members at once.
 */
export const rosterWriteOps = [
  defineOp({
    name: "members.add",
    summary:
      "한 기수에 회원을 일괄 추가합니다. 기수가 미리 생성되어 있어야 하며, 해당 기수에 이미 존재하는 이름은 거부합니다.",
    capability: "members:write",
    risk: "low",
    input: z.object({
      names: list('추가할 이름 목록. 쉼표로 구분할 수 있습니다. 예: "홍길동, 김철수".'),
      generation: z
        .number()
        .int()
        .min(0)
        .describe("가입 기수 번호. 예: 9. 존재하지 않는 기수는 generations_add로 먼저 생성합니다."),
      grade: grade.optional().describe("등급: junior, senior, active_ob, ob. 생략 시 junior."),
      department: z.string().min(1).optional().describe("학과. 추가하는 전원에게 적용합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("members_add"),
    examples: ['aiku members add --names "홍길동, 김철수" --generation 9 --grade junior'],
    requests: ["9기 홍길동, 김철수를 주니어로 추가해줘", "9기에 컴퓨터학과 이영희 추가"],
  }),
  defineOp({
    name: "members.update",
    summary:
      "선택한 회원의 등급, 학과, 이름, 가입 기수를 일괄 변경하고 회원별 변경 전후 값을 반환합니다. 변경할 값은 set_으로 시작하는 인자로 지정합니다.",
    capability: "members:write",
    risk: "low",
    input: z.object({
      ...memberSelector,
      set_grade: grade
        .optional()
        .describe(
          "변경할 등급: junior, senior, active_ob, ob. 지정한 등급은 고정되어(grade_pinned) OB 자동 전환 규칙을 적용하지 않습니다. set_grade_pinned를 지정하면 해당 값을 따릅니다.",
        ),
      set_grade_pinned: z
        .boolean()
        .optional()
        .describe(
          "등급 고정 여부. false를 지정하면 OB 자동 전환 규칙(최신 기수보다 두 기수 이상 앞선 회원은 OB)을 적용합니다.",
        ),
      set_department: z.string().optional().describe('변경할 학과. ""을 지정하면 값을 비웁니다.'),
      set_name: z
        .string()
        .min(1)
        .optional()
        .describe("변경할 이름. 회원 한 명을 선택한 경우에만 지정할 수 있습니다."),
      set_generation: z
        .number()
        .int()
        .min(0)
        .optional()
        .describe("변경할 가입 기수 번호. 존재하는 기수여야 합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("members_update"),
    examples: [
      "aiku members update --generation 8 --set-grade senior",
      'aiku members update --members "홍길동" --set-department "통계학과"',
    ],
    requests: [
      "8기 전원 시니어로 바꿔줘",
      "홍길동 학과를 통계학과로 고쳐줘",
      "김철수 등급 고정 풀어줘",
    ],
  }),
  defineOp({
    name: "members.remove",
    summary:
      "탈회한 회원을 명단에서 삭제합니다. 이름 또는 id로만 지정할 수 있으며 조건으로는 선택할 수 없습니다. 계정, 프로필, 직책, 출결, 활동 점수가 함께 삭제되고 프로젝트, 발표, 리뷰에는 이름만 남습니다. 먼저 dry_run으로 함께 삭제되는 항목을 제시해야 합니다.",
    capability: "members:write",
    risk: "low",
    input: z.object({
      members: list(
        '삭제할 회원 이름 또는 id 목록. 동명이인은 "홍길동(7)" 형식으로 가입 기수를 지정합니다.',
      ),
      dry_run: dryRun,
    }),
    rpc: rpc("members_remove"),
    examples: ['aiku members remove --members "홍길동(8)" --dry-run'],
    requests: ["홍길동 탈회 처리해줘", "8기 김철수, 이영희 명단에서 빼줘"],
  }),
  defineOp({
    name: "positions.list",
    summary:
      "한 기수의 직책(회장, 부회장, 기술학술부장)별 담당 회원을 조회합니다. 기수를 생략하면 최신 기수를 조회합니다.",
    capability: "positions:read",
    risk: "read",
    input: z.object({ generation: positionGeneration }),
    rpc: rpc("positions_list"),
    examples: ["aiku positions list", "aiku positions list --generation 7"],
    requests: ["지금 임원 누구야?", "7기 회장 누구였어?"],
  }),
  defineOp({
    name: "positions.set",
    summary:
      "회원에게 한 기수의 직책을 지정합니다. 기존 담당자는 해제되며 replaced로 반환합니다(keep_others를 지정하면 유지). 직책 변경은 실행하는 회원의 권한에도 영향을 줄 수 있으므로 먼저 dry_run으로 변경 내용을 제시해야 합니다.",
    capability: "positions:write",
    risk: "low",
    input: z.object({
      member: positionMember,
      title: positionTitle,
      generation: positionGeneration,
      keep_others: z
        .boolean()
        .optional()
        .describe("기존 담당자를 해제하지 않고 함께 지정합니다. 기본값 false."),
      dry_run: dryRun,
    }),
    rpc: rpc("positions_set"),
    examples: [
      'aiku positions set --member "홍길동" --title president --generation 9',
      'aiku positions set --member "김철수" --title tech',
    ],
    requests: ["9기 회장은 홍길동으로 해줘", "김철수를 기술학술부장으로"],
  }),
  defineOp({
    name: "positions.remove",
    summary:
      "회원의 한 기수 직책을 해제합니다. title을 생략하면 해당 기수의 모든 직책을 해제합니다.",
    capability: "positions:write",
    risk: "low",
    input: z.object({
      member: positionMember,
      title: positionTitle.optional(),
      generation: positionGeneration,
      dry_run: dryRun,
    }),
    rpc: rpc("positions_remove"),
    examples: ['aiku positions remove --member "홍길동" --title vice_president'],
    requests: ["홍길동 부회장에서 빼줘"],
  }),
  defineOp({
    name: "generations.add",
    summary:
      "새 기수를 생성합니다. 최신 기수가 되면 두 기수 이상 앞선 회원은 OB로 전환되고, 이전 기수 임원의 권한은 새 임원을 지정할 때까지 해제됩니다. 먼저 dry_run으로 OB 전환 대상을 제시해야 합니다. 다음 기수는 root만 생성할 수 있습니다.",
    capability: "generations:write",
    risk: "low",
    input: z.object({
      number: z.number().int().min(0).max(999).describe("생성할 기수 번호. 예: 9."),
      dry_run: dryRun,
    }),
    rpc: rpc("generations_add"),
    examples: ["aiku generations add --number 9 --dry-run"],
    requests: ["9기 만들어줘"],
  }),
] as const;
