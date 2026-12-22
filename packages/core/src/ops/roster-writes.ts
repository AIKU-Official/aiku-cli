import { z } from "zod";
import { defineOp } from "../define-op";
import { dryRun, list, memberSelector, rpc } from "../fields";

/**
 * One member named for a position: a name, or a name with the joining
 * generation ("이찬(7)") when several share it, or an id. Here `generation` is
 * the position's generation, so it cannot tell namesakes apart.
 */
const positionMember = z
  .string()
  .min(1)
  .describe('회원 이름이나 id. 같은 이름이 여럿이면 "이찬(7)"처럼 가입 기수를 붙입니다.');

const positionGeneration = z
  .number()
  .int()
  .min(0)
  .optional()
  .describe("직책의 기수 번호. 빼면 가장 최근 기수.");

const title = z
  .string()
  .min(1)
  .describe("직책: 회장, 부회장, 기술학술부장. positions_list가 받는 값을 알려 줍니다.");

/**
 * Writing the roster: members, their positions, generations. Members are chosen
 * as SQL's WHERE (the member selector) and changed with set_* arguments, so one
 * command changes many members at once.
 */
export const rosterWriteOps = [
  defineOp({
    name: "members.add",
    summary:
      "한 기수에 회원 여러 명을 한 번에 추가합니다. 기수는 미리 있어야 하고, 그 기수에 이미 있는 이름은 받지 않습니다.",
    capability: "members:write",
    risk: "low",
    input: z.object({
      names: list('추가할 이름 목록. "홍길동, 김철수"처럼 쉼표로 나눠도 됩니다.'),
      generation: z
        .number()
        .int()
        .min(0)
        .describe("가입 기수 번호. 9기면 9. 없는 기수는 generations_add로 먼저 만듭니다."),
      grade: z
        .string()
        .min(1)
        .optional()
        .describe(
          "등급: 주니어, 시니어, 활동OB, OB (junior, senior, active_ob, ob도 됩니다). 빼면 주니어.",
        ),
      department: z.string().min(1).optional().describe("학과. 모두에게 같이 적힙니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("members_add"),
    examples: ["9기 홍길동, 김철수를 주니어로 추가해줘", "9기에 컴퓨터학과 이영희 추가"],
  }),
  defineOp({
    name: "members.update",
    summary:
      "고른 회원들의 등급, 학과, 이름, 가입 기수를 한 번에 바꾸고, 회원마다 바뀌기 전과 후를 보여 줍니다. 바꿀 값은 set_로 시작하는 인자로 줍니다.",
    capability: "members:write",
    risk: "low",
    input: z.object({
      ...memberSelector,
      set_grade: z
        .string()
        .min(1)
        .optional()
        .describe(
          "바꿀 등급: 주니어, 시니어, 활동OB, OB. 이렇게 정한 등급은 고정되어(grade_pinned) 자동 OB 규칙이 바꾸지 않습니다. set_grade_pinned를 주면 그 값을 따릅니다.",
        ),
      set_grade_pinned: z
        .boolean()
        .optional()
        .describe(
          "등급 고정. false면 다시 자동 OB 규칙(최근 기수보다 두 기수 이상 앞이면 OB)을 따릅니다.",
        ),
      set_department: z.string().optional().describe('바꿀 학과. ""면 비웁니다.'),
      set_name: z.string().min(1).optional().describe("바꿀 이름. 한 명을 골랐을 때만 씁니다."),
      set_generation: z
        .number()
        .int()
        .min(0)
        .optional()
        .describe("바꿀 가입 기수 번호. 그 기수가 있어야 합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("members_update"),
    examples: [
      "8기 전원 시니어로 바꿔줘",
      "홍길동 학과를 통계학과로 고쳐줘",
      "김철수 등급 고정 풀어줘",
    ],
  }),
  defineOp({
    name: "members.remove",
    summary:
      "탈회한 회원을 명단에서 지웁니다. 이름이나 id로만 고르고 조건으로는 지우지 않습니다. 계정·프로필·직책·출결·활동 점수가 함께 지워지고 프로젝트·발표·리뷰에는 이름만 남으니, 먼저 dry_run으로 무엇이 함께 지워지는지 보여 주세요.",
    capability: "members:write",
    risk: "low",
    input: z.object({
      members: list(
        '지울 회원 목록: 이름이나 id. 같은 이름이 여럿이면 "이찬(7)"처럼 가입 기수를 붙입니다.',
      ),
      dry_run: dryRun,
    }),
    rpc: rpc("members_remove"),
    examples: ["홍길동 탈회 처리해줘", "8기 김철수, 이영희 명단에서 빼줘"],
  }),
  defineOp({
    name: "positions.list",
    summary:
      "한 기수의 직책(회장, 부회장, 기술학술부장)을 누가 맡았는지 봅니다. 빼면 가장 최근 기수.",
    capability: "positions:read",
    risk: "read",
    input: z.object({ generation: positionGeneration }),
    rpc: rpc("positions_list"),
    examples: ["지금 임원 누구야?", "7기 회장 누구였어?"],
  }),
  defineOp({
    name: "positions.set",
    summary:
      "회원에게 한 기수의 직책을 맡깁니다. 그 직책을 맡던 사람은 빠지고 replaced에 나옵니다(keep_others면 함께 맡습니다). 직책을 넘기면 내 권한이 바뀔 수 있으니 먼저 dry_run으로 보여 주세요.",
    capability: "positions:write",
    risk: "low",
    input: z.object({
      member: positionMember,
      title,
      generation: positionGeneration,
      keep_others: z
        .boolean()
        .optional()
        .describe("true면 그 직책을 맡던 사람을 빼지 않고 함께 맡깁니다. 기본은 바꾸기."),
      dry_run: dryRun,
    }),
    rpc: rpc("positions_set"),
    examples: ["9기 회장은 홍길동으로 해줘", "김철수를 기술학술부장으로"],
  }),
  defineOp({
    name: "positions.remove",
    summary: "회원의 한 기수 직책을 뺍니다. title을 빼면 그 기수에서 맡은 직책을 모두 뺍니다.",
    capability: "positions:write",
    risk: "low",
    input: z.object({
      member: positionMember,
      title: title.optional(),
      generation: positionGeneration,
      dry_run: dryRun,
    }),
    rpc: rpc("positions_remove"),
    examples: ["홍길동 부회장에서 빼줘"],
  }),
  defineOp({
    name: "generations.add",
    summary:
      "새 기수(N기)를 만듭니다. 가장 최근 기수가 되면 두 기수 이상 앞선 회원이 OB가 되고, 지난 기수 임원의 권한이 새 임원을 정할 때까지 사라집니다. 먼저 dry_run으로 누가 OB가 되는지 보여 주세요. root가 아니면 다음 기수는 만들 수 없습니다.",
    capability: "generations:write",
    risk: "low",
    input: z.object({
      number: z.number().int().min(0).max(999).describe("만들 기수 번호. 9기면 9."),
      dry_run: dryRun,
    }),
    rpc: rpc("generations_add"),
    examples: ["9기 만들어줘"],
  }),
] as const;
