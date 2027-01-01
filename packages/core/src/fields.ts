import { z } from "zod";
import type { Database } from "./ops.types";

/**
 * The argument fragments operations share, so one idea is asked for in one way
 * everywhere: a season, a member, a set of members, a dry run.
 */

/**
 * The database function an operation runs. ops.types.ts is generated from the
 * database (`pnpm db:types:ops` in aiku-page), so a name the ops schema lacks does
 * not compile.
 */
export const rpc = <Name extends keyof Database["ops"]["Functions"]>(name: Name): Name => name;

/** How a season is written in a command. Answers show the stored names (26-여름, 26-겨울). */
export const SEASONS = "26-1, 26-summer, 26-2, 26-winter";

export const season = z.string().min(1).optional().describe(`시즌: ${SEASONS}. 생략 시 현재 시즌.`);
export const member = z
  .string()
  .min(1)
  .describe(
    '회원 이름 또는 id. 동명이인은 "홍길동(7)" 형식 또는 generation으로 가입 기수를 지정합니다.',
  );
/**
 * One member where no generation is asked for beside the name: a name, a name with
 * the joining generation ("홍길동(7)") when several share it, or an id.
 */
export const oneMember = z
  .string()
  .min(1)
  .describe('회원 이름 또는 id. 동명이인은 "홍길동(7)" 형식으로 가입 기수를 지정합니다.');
export const generation = z.number().int().min(0).optional().describe("가입 기수 번호. 예: 8.");
/** The codes of session_kinds, in its order; momentum is Senior Momentum. */
export const PROGRAMS = "deepintodeep, juniormomentum, momentum(Senior Momentum), seminar";
export const KINDS = `${PROGRAMS}; Networking Day: ot, mt, hyskai, invitedtalk(연사 초청), homecoming, networkingday(그 외); AIKUTHON: juniorthon, aikuthon, jointcontest(협업 대회); conference; afterparty, academic, holiday, notice`;

/** An activity over its kinds (activity_programs.code). */
export const program = z
  .string()
  .min(1)
  .optional()
  .describe(
    "프로그램의 코드. 하위 종류를 모두 포함합니다: deepintodeep, momentum(Junior와 Senior), seminar, networkingday, aikuthon, conference.",
  );

export const kind = z
  .string()
  .min(1)
  .optional()
  .describe(`일정 종류의 코드: ${KINDS}. session_kinds_list로 조회합니다.`);
export const number = z.number().int().positive().optional().describe("회차 번호. 예: 12.");
export const date = z
  .string()
  .regex(/^\d{4}-\d{2}-\d{2}$/)
  .describe("날짜(YYYY-MM-DD). 예: 2026-12-22.");
/**
 * A day known only as far as its year or month: 2024, 2024-10 or 2024-10-19, kept
 * and given back as precisely as it was written. "" clears it. One pattern, so that
 * an agent and the command line read it as plain text; whether the day exists
 * (2024-02-30) is checked apart.
 */
export const partialDate = z
  .string()
  .regex(/^(\d{4}(-(0[1-9]|1[0-2])(-(0[1-9]|[12]\d|3[01]))?)?)?$/, {
    error: "날짜는 YYYY, YYYY-MM 또는 YYYY-MM-DD 형식이어야 합니다.",
    abort: true,
  })
  .refine((value) => value.length < 10 || z.iso.date().safeParse(value).success, {
    error: "존재하지 않는 날짜입니다.",
  })
  .describe(
    "날짜(YYYY-MM-DD). 정확한 날짜를 모르면 연도(YYYY) 또는 연·월(YYYY-MM)만 지정합니다. 예: 2024, 2024-10, 2024-10-19.",
  );

/**
 * The standing values a command picks from, each list here once: lowercase English
 * codes, whatever name the site shows for them, and no code means two things. The
 * database (ops.terms) holds the same ones and refuses any other.
 */
export const attendanceStatus = z
  .enum(["present", "late", "excused_late", "absent", "excused_absent"])
  .describe(
    "출결 상태: present(출석), late(무단지각), excused_late(인정 지각), absent(무단결석), excused_absent(인정결석).",
  );
export const grade = z
  .enum(["junior", "senior", "active_ob", "ob"])
  .describe("등급: junior(주니어), senior(시니어), active_ob(활동 OB), ob(OB).");
/**
 * The positions of a generation: the president, the vice president, five departments.
 * The site's tests compare them with the database's.
 */
export const POSITIONS = [
  "president",
  "vice_president",
  "planning_lead",
  "finance_lead",
  "relations_lead",
  "publicity_lead",
  "tech_lead",
  "planning_member",
  "finance_member",
  "relations_member",
  "publicity_member",
  "tech_member",
] as const;
/**
 * A position, and of which generation: president is that of the generation in office,
 * president:9 that of the 9th. One pattern and not an enum beside it, for the `aiku`
 * command reads the first text branch of a union and would take nothing but the enum.
 */
export const positionTitle = z
  .string()
  .regex(new RegExp(`^(${POSITIONS.join("|")})(:[0-9]{1,3})?$`), {
    error: `직책은 다음 중 하나여야 하며, 뒤에 기수를 지정할 수 있습니다(예: president:9): ${POSITIONS.join(", ")}.`,
  })
  .describe(
    "직책: president(회장), vice_president(부회장), planning_lead(기획집행부장), finance_lead(재정총무부장), relations_lead(대외협력부장), publicity_lead(홍보전략부장), tech_lead(기술학술부장), planning_member(기획집행부원), finance_member(재정총무부원), relations_member(대외협력부원), publicity_member(홍보전략부원), tech_member(기술학술부원). 기수는 콜론 뒤에 번호로 지정합니다. 예: president:9(9기 회장). 기수를 생략하면 현재 기수의 직책입니다.",
  );
/** The rights access.set gives, from the foot of the pyramid up. The root's is handed over by the root alone. */
export const givenAccess = z.enum(["external", "general", "tech", "presidency"]);

/** An address on the web, or "" to clear it. Which site it must be on is the database's to check. */
export const webAddress = (description: string) =>
  z
    .string()
    .regex(/^(https?:\/\/\S+)?$/)
    .optional()
    .describe(description);

/** A list typed as a JSON array or as one string split by commas ("홍길동, 김철수"). */
export const list = (description: string) =>
  z.union([z.array(z.string().min(1)).min(1), z.string().min(1)]).describe(description);

/** A list that replaces the stored one; an empty list clears it. */
export const replacement = (description: string, item: z.ZodString = z.string().min(1)) =>
  z.union([z.array(item), z.string()]).describe(description);

/**
 * What papers (publications) and awards and notices (news) ask and answer alike. They
 * are areas apart over one table, so what is said of both is written here once.
 */
export const DATED_ITEMS =
  "결과는 날짜의 최신순으로 반환합니다. 연도만 지정된 항목은 같은 해의 날짜가 있는 항목 다음에, 날짜가 없는 항목은 마지막에 위치합니다. published_on은 저장된 형식(연도, 연·월, 연·월·일) 그대로 반환합니다. count는 조건에 해당하는 전체 건수입니다.";
export const ROSTER_ONLY =
  '동명이인은 "홍길동(7)" 형식으로 기수를 지정합니다. 명단에 없는 사람은 지정할 수 없으며, people_count의 전체 인원수에만 포함합니다.';
export const venues = (names: string, examples: string) =>
  list(
    `${names} 목록. 하나라도 일치하는 항목을 포함합니다. 대소문자는 구분하지 않으며 venue의 첫 단어부터 단어 단위로 비교합니다. ${examples}`,
  ).optional();
export const peopleCount = (counts: string, when: string) =>
  z
    .number()
    .int()
    .min(0)
    .max(1000)
    .optional()
    .describe(
      `${counts} 회원과 명단에 없는 사람을 모두 포함합니다. ${when} 사이트에는 회원 이름 뒤에 나머지 인원이 "외 N인"으로 표시됩니다. members의 회원 수보다 작은 값은 거부하며, 0을 지정하면 값을 비웁니다.`,
    );
export const summaryText = z
  .string()
  .optional()
  .describe('한두 문장의 요약. ""을 지정하면 값을 비웁니다.');

/**
 * People who are not on the roster (participants from other societies, members
 * who withdrew), kept as plain names. A name in a members list must be a roster
 * member, so a typo is refused rather than becoming a stranger.
 */
export const guests = list(
  "명단에 없는 참가자(타 학회 참가자, 탈회자)의 이름 목록. 회원과 연결하지 않고 이름만 저장합니다.",
);

/**
 * A set of members, as SQL's WHERE: names or ids, or filters. The database
 * (ops.select_members) reads exactly these keys, refuses names with a grade or with all
 * (a generation beside names only says which of the namesakes is meant), and refuses an
 * empty choice, so a command never reaches everyone by accident.
 */
export const memberSelector = {
  members: list(
    '회원 이름 또는 id 목록. 동명이인은 "홍길동(7)" 형식 또는 generation으로 기수를 지정합니다. grade, all과 함께 사용할 수 없습니다.',
  ).optional(),
  generation: z
    .number()
    .int()
    .min(0)
    .optional()
    .describe(
      "해당 기수 전원을 선택합니다. members와 함께 지정하면 이름을 그 기수에서 찾습니다. 예: 8.",
    ),
  grade: grade.optional().describe("해당 등급 전원을 선택합니다: junior, senior, active_ob, ob."),
  include_ob: z
    .boolean()
    .optional()
    .describe(
      "generation 또는 all로 선택할 때 OB 포함 여부. members에는 적용되지 않습니다. 기본값 false.",
    ),
  all: z.boolean().optional().describe("활동 중인 회원 전원을 선택합니다."),
};

/** Every write takes it: the plan comes back and nothing is kept. */
export const dryRun = z
  .boolean()
  .optional()
  .describe(
    "변경 내용만 반환하고 저장하지 않습니다. 쓰기 연산은 저장 전에 이 옵션으로 변경 계획을 확인합니다. 등급, 직책, 권한의 규칙에 맞지 않는 변경은 warnings로 안내합니다.",
  );

/**
 * One file to upload: its name (with the extension) and size. A dry run answers
 * with where to PUT it; the real run sends the same item with the `path` the
 * dry run gave, once the file is up.
 */
export const uploadItem = (description: string) =>
  z
    .object({
      name: z.string().min(1).describe("확장자를 포함한 파일 이름. 예: slides.pdf."),
      bytes: z.number().int().positive().describe("파일 크기(바이트)."),
      path: z
        .string()
        .min(1)
        .optional()
        .describe("dry run이 반환한 path. 파일 업로드 후 저장할 때만 지정합니다."),
    })
    .describe(description);
