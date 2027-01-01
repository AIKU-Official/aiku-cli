import { z } from "zod";
import { defineOp } from "../define-op";
import { dryRun, grade, list, memberSelector, oneMember, positionTitle, rpc } from "../fields";

/** The position's generation, so it cannot tell namesakes apart (oneMember does). */
const positionGeneration = z
  .number()
  .int()
  .min(0)
  .optional()
  .describe("직책의 기수 번호. 생략 시 현재 기수. 리크루팅 중인 차기 기수도 지정할 수 있습니다.");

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
      "선택한 회원의 등급, 학과, 이름, 가입 기수를 일괄 변경하고 회원별 변경 전후 값을 반환합니다. 변경할 값은 set_으로 시작하는 인자로 지정합니다. 등급이 OB로 변경되면 권한이 외부로, OB에서 다른 등급으로 변경되면 일반으로 변경됩니다(access.set으로 조정).",
    capability: "members:write",
    risk: "low",
    input: z.object({
      ...memberSelector,
      set_grade: grade
        .optional()
        .describe(
          "변경할 등급: junior, senior, active_ob, ob. 시즌이 시작된 최신 기수보다 한 기수 이상 앞선 회원에게 junior를, 두 기수 이상 앞선 회원에게 senior를 지정하면 등급이 고정되어(grade_pinned) 자동으로 전환되지 않습니다. set_grade_pinned를 지정하면 해당 값을 따릅니다.",
        ),
      set_grade_pinned: z
        .boolean()
        .optional()
        .describe(
          "등급 고정 여부. true를 지정하면 새 시즌이 시작되어도 등급이 자동으로 변경되지 않습니다. false를 지정하면 자동 전환 규칙(시즌이 시작된 최신 기수의 직전 기수는 시니어, 두 기수 이상 앞선 회원은 OB)을 적용합니다.",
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
      "탈회한 회원을 명단에서 삭제합니다. 이름 또는 id로만 지정할 수 있으며 조건으로는 선택할 수 없습니다. 계정, 프로필, 직책, 권한, 출결, 활동 점수, 캘린더 구독 주소가 함께 삭제되고 프로젝트, 발표, AIKUTHON 기록에는 이름만 남습니다. 먼저 dry_run으로 함께 삭제되는 항목을 제시해야 합니다.",
    capability: "members:write",
    risk: "low",
    destructive: true,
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
      "한 기수의 조직도(회장, 부회장, 각 부서장과 부원)를 직책별 담당 회원으로 조회합니다. 기수를 생략하면 현재 기수를 조회합니다. 리크루팅 중인 차기 기수(next_generation)도 지정할 수 있습니다. 직책은 title(회장), code(president:9), generation(9기)으로 반환합니다. shared_rights_day(공동 권한 시작일)은 해당 기수에 배정된 권한이 이전 기수의 권한과 함께 적용되기 시작하는 날, handover_day(권한 전환일)은 해당 기수에 배정된 권한만 적용되기 시작하는 날이며, 정해지지 않은 날짜는 null입니다. 권한은 직책이 아니라 access.list로 조회합니다.",
    capability: "positions:read",
    risk: "read",
    input: z.object({ generation: positionGeneration }),
    rpc: rpc("positions_list"),
    examples: ["aiku positions list", "aiku positions list --generation 7"],
    requests: ["지금 임원 누구야?", "부서장 누구누구야?", "7기 회장 누구였어?"],
  }),
  defineOp({
    name: "positions.set",
    summary:
      "회원에게 한 기수의 직책을 지정합니다. 기존 담당자는 해제되며 replaced로 반환합니다(keep_others를 지정하면 유지). 부원은 여러 명이므로 기존 부원을 유지합니다. 직책 자체에는 권한이 없으며, 회장과 부회장을 지정하면 회장단 권한이, 기술학술부장을 지정하면 기술학술부장 권한이 해당 기수에 함께 배정되고(access) 해제된 담당자의 해당 권한은 회수됩니다. 배정된 권한은 access.set으로 변경할 수 있습니다. 다른 기수의 직책은 title에 president:9와 같이 기수를 함께 지정합니다. 차기 기수의 직책도 차기 기수 또는 리크루팅 회차가 등록되어 있으면 미리 지정할 수 있습니다. 차기 기수에 함께 배정된 권한은 공동 권한 시작일(shared_rights_day)부터 현재 기수의 권한과 함께 적용되며, 회장, 부회장과 부장의 직책도 같은 날부터 공개 페이지에 표시됩니다. 부원은 공개 페이지에 표시되지 않습니다. 직책 변경은 실행하는 회원의 권한에도 영향을 줄 수 있으므로 먼저 dry_run으로 변경 내용을 제시해야 합니다.",
    capability: "positions:write",
    risk: "low",
    input: z.object({
      member: oneMember,
      title: positionTitle,
      keep_others: z
        .boolean()
        .optional()
        .describe(
          "기존 담당자를 해제하지 않고 함께 지정합니다. 기본값은 부원 true, 그 외 직책 false.",
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("positions_set"),
    examples: [
      'aiku positions set --member "홍길동" --title president:9',
      'aiku positions set --member "김철수" --title tech_lead',
      'aiku positions set --member "이영희" --title planning_member:9',
    ],
    requests: [
      "9기 회장은 홍길동으로 지정해줘",
      "김철수를 기술학술부장으로",
      "이영희를 9기 기획집행부원으로",
    ],
  }),
  defineOp({
    name: "positions.remove",
    summary:
      "회원의 한 기수 직책을 해제합니다. 직책의 기수는 title에 vice_president:9와 같이 지정하며, 생략하면 현재 기수입니다. title을 생략하면 generation으로 지정한 기수(생략 시 현재 기수)의 모든 직책을 해제합니다. 직책과 함께 배정된 권한도 회수되며, access.set으로 배정한 다른 권한은 유지됩니다.",
    capability: "positions:write",
    risk: "low",
    destructive: true,
    input: z.object({
      member: oneMember,
      title: positionTitle.optional(),
      generation: positionGeneration.describe(
        "title을 생략하고 한 기수의 모든 직책을 해제할 때 지정하는 기수 번호. 생략 시 현재 기수. title에 지정한 기수와 다른 번호는 거부합니다.",
      ),
      dry_run: dryRun,
    }),
    rpc: rpc("positions_remove"),
    examples: [
      'aiku positions remove --member "홍길동" --title vice_president',
      'aiku positions remove --member "이영희" --title vice_president:9',
      'aiku positions remove --member "김철수" --generation 9',
    ],
    requests: ["홍길동 부회장에서 빼줘", "이영희를 9기 부회장에서 해제해줘"],
  }),
  defineOp({
    name: "generations.add",
    summary:
      "새 기수를 생성합니다. 등급은 생성 시점이 아니라 새 기수의 시즌 시작일(season_start_day, OT)에 자동으로 변경되며, 직전 기수의 주니어는 시니어로, 두 기수 이상 앞선 회원은 OB(transition.active_ob_set으로 지정한 회원은 활동 OB)로 전환되고 OB의 권한은 외부로 변경됩니다(등급이 고정된 회원 제외). 기수에 배정된 권한은 생성 시점이 아니라 권한 전환일(handover_day, 최종합격자 발표일의 다음 날)에 전환되므로 미리 생성할 수 있습니다. 최종합격자 발표일이 지정되지 않은 동안 handover_day는 null이며 권한은 전환되지 않습니다. 리크루팅 회차가 없는 기수는 첫 시즌 시작일에 권한이 전환되며, 해당 날짜가 이미 지난 경우 access_ended로 권한이 종료되는 회원을 반환합니다. 먼저 dry_run으로 시니어 전환 대상(promoted_to_senior), OB 전환 대상(retired_to_ob), 활동 OB 전환 대상(staying_active_ob), 권한이 종료되는 회원을 제시해야 합니다.",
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
