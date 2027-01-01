import { z } from "zod";
import { defineOp } from "../define-op";
import { date, dryRun, PROGRAMS, replacement, rpc } from "../fields";

/**
 * The change from one generation to the next (기수 전환): what the next one needs is
 * prepared as a plan (transition.*_set) and transition.run makes it the record, step by
 * step. Naming the officers is positions.set; rights and grades change by themselves on
 * handover_day and season_start_day. It is always about the generation of the newest round.
 */

/** One person who joins. */
const newMember = z.object({
  name: z.string().min(1).describe("이름."),
  department: z.string().optional().describe("학과. 생략할 수 있습니다."),
  grade: z
    .enum(["junior", "senior"])
    .optional()
    .describe("합격한 직급: junior(주니어), senior(시니어). 생략 시 junior."),
});

export const transitionOps = [
  defineOp({
    name: "transition.get",
    summary:
      "기수 전환의 진행 상태를 조회합니다. steps는 순서대로 나열한 체크리스트로, prepare(임원 지정, 활동 OB 지정, 신입 회원 명단, 정기 활동 일정), run(transition.run이 실행하는 단계), day(지정된 날짜에 자동으로 적용되는 권한 이전, 등급 변경, 활동 점수 집계)로 구분되며 상태는 done(완료), todo(미완료), waiting(날짜 대기)입니다. 상태는 실제 데이터로 판정하므로 다른 연산으로 입력한 내용도 반영됩니다. run.state는 waiting(실행 불가, 사유는 blocked_by), ready(실행 가능), started(중단되어 남은 단계가 있음), done(완료)입니다. active_ob.candidates는 시즌 시작일에 OB로 변경되는 시니어, sessions는 방학 시즌과 이어지는 학기 시즌(term)의 정기 활동이며, dates는 아직 일정에 등록되지 않은 계획, draft는 프로그램의 정기 요일로 계산한 초안, registered_dates는 이미 일정에 등록된 날짜입니다. days_off는 초안에서 제외한 공휴일과 시험 기간입니다. 대상은 최신 리크루팅 회차의 기수이며, 해당 기수가 없으면 generation이 null입니다.",
    capability: "transition:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("transition_get"),
    examples: ["aiku transition get"],
    requests: ["기수 전환 어디까지 됐어?", "9기 준비 뭐 남았어?", "이번에 OB 되는 사람 누구야?"],
  }),
  defineOp({
    name: "transition.active_ob_set",
    summary:
      "새 시즌이 시작될 때 OB가 아니라 활동 OB가 되는 시니어를 지정합니다. 목록 전체를 대체하며, 지정하지 않은 시니어는 OB가 됩니다. 등급은 즉시 변경되지 않고 시즌 시작일(season_start_day)에 자동으로 변경됩니다. 활동 OB는 일반 권한을 유지하고 OB의 권한은 외부로 변경됩니다. 대상은 transition.get의 active_ob.candidates입니다.",
    capability: "transition:write",
    risk: "low",
    destructive: true,
    input: z.object({
      members: replacement(
        '활동 OB가 되는 회원의 이름 또는 id 전체 목록. 해당 회원이 없으면 빈 목록 []을 지정합니다. 예: "홍길동, 김철수".',
      ),
      dry_run: dryRun,
    }),
    rpc: rpc("transition_active_ob_set"),
    examples: ['aiku transition active-ob-set --members "홍길동, 김철수"'],
    requests: ["홍길동, 김철수는 다음 시즌에 활동 OB로 남아", "7기는 전부 OB로 보내줘"],
  }),
  defineOp({
    name: "transition.members_set",
    summary:
      "차기 기수의 신입 회원 명단을 계획으로 저장합니다. 목록 전체를 대체합니다. 명단은 transition.run을 실행할 때까지 공개되지 않으며 회원으로 등록되지 않습니다.",
    capability: "transition:write",
    risk: "low",
    destructive: true,
    input: z.object({
      rows: z
        .union([z.array(newMember), z.string()])
        .describe(
          '신입 회원 전체 목록. 배열 [{"name": "홍길동", "department": "컴퓨터학과"}] 또는 텍스트 "홍길동, 컴퓨터학과; 김철수, 통계학과, senior". 시니어로 합격한 회원은 grade를 senior로 지정하며, 생략 시 주니어입니다. 빈 목록 []을 지정하면 명단을 비웁니다.',
        ),
      dry_run: dryRun,
    }),
    rpc: rpc("transition_members_set"),
    examples: ['aiku transition members-set --rows "홍길동, 컴퓨터학과; 김철수, 통계학과, senior"'],
    requests: ["9기 합격자 명단 넣어줘: 홍길동 컴퓨터학과, 김철수 통계학과 시니어"],
  }),
  defineOp({
    name: "transition.sessions_set",
    summary:
      "차기 기수의 첫 방학 시즌과 이어지는 학기 시즌에 진행할 정기 활동의 날짜를 프로그램별 계획으로 저장합니다. 해당 프로그램의 계획 전체를 대체하며, 이미 일정에 등록된 회차는 변경하지 않습니다. draft를 지정하면 프로그램의 정기 요일(schedule.meetings_get)에 맞춰 OT 다음 날부터 학기의 기말고사 전까지(미등록 시 개강 후 16주), 일정에 등록된 공휴일과 시험 기간을 제외한 날짜를 저장합니다. from과 count를 함께 지정하면 시작일부터 해당 횟수만큼만 저장합니다. 회차 번호는 transition.run이 방학부터 학기까지 날짜순으로 이어서 부여하며, 그때까지 일정에 표시되지 않습니다. 학기 일정은 나중에 계획하고 transition.run을 다시 실행하여 추가할 수 있습니다. 발표자는 실행 후 schedule.set으로 지정합니다.",
    capability: "transition:write",
    risk: "low",
    destructive: true,
    input: z.object({
      kind: z
        .string()
        .min(1)
        .optional()
        .describe(
          `프로그램의 코드: ${PROGRAMS}. draft와 함께 생략하면 모든 프로그램에 적용합니다.`,
        ),
      dates: replacement(
        "해당 프로그램의 전체 날짜 목록(YYYY-MM-DD). 빈 목록 []을 지정하면 비웁니다.",
        date,
      ).optional(),
      draft: z.boolean().optional().describe("정기 요일로 계산한 초안을 저장합니다."),
      from: date.optional().describe("초안의 시작일(YYYY-MM-DD). draft와 함께 지정합니다."),
      count: z
        .number()
        .int()
        .min(1)
        .optional()
        .describe("초안에서 저장할 횟수. 생략 시 전체. draft와 함께 지정합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("transition_sessions_set"),
    examples: [
      "aiku transition sessions-set --draft",
      "aiku transition sessions-set --kind deepintodeep --draft --from 2027-01-14 --count 12",
      "aiku transition sessions-set --kind seminar --dates 2027-01-14,2027-01-21",
    ],
    requests: [
      "다음 시즌 정기 활동 일정 초안으로 채워줘",
      "DeepIntoDeep은 1월 14일부터 12회로 잡아줘",
      "세미나는 1월 14일이랑 21일만 할게",
    ],
  }),
  defineOp({
    name: "transition.run",
    summary:
      "저장된 계획으로 기수 전환을 실행합니다. 차기 기수 생성, 신입 회원 등록, 프로그램별 정기 활동 일정 등록을 순서대로 진행합니다. 최종합격자 발표일(recruiting_final_day)부터 실행할 수 있으며, 등록된 회원과 일정은 즉시 사이트에 표시됩니다. 전환 전체를 한 번에 되돌릴 수 없으므로 먼저 dry_run과 transition.get으로 실행할 단계를 제시하고 확인을 받아야 합니다. step을 지정하면 해당 단계만 실행하며, 단계마다 전부 저장되거나 전혀 저장되지 않습니다. 중단된 경우 다시 실행하면 남은 단계만 진행합니다. 권한과 등급은 이 연산이 아니라 각각 권한 전환일과 시즌 시작일에 자동으로 변경됩니다.",
    capability: "transition:write",
    risk: "low",
    destructive: true,
    input: z.object({
      step: z
        .enum(["generation", "members", "deepintodeep", "juniormomentum", "momentum", "seminar"])
        .optional()
        .describe("실행할 단계. 생략 시 남은 단계를 모두 실행합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("transition_run"),
    examples: ["aiku transition run --dry-run", "aiku transition run"],
    requests: ["9기로 전환 실행해줘", "멈춘 전환 이어서 해줘"],
  }),
] as const;
