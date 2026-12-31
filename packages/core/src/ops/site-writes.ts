import { z } from "zod";
import { defineOp } from "../define-op";
import {
  date,
  DATED_ITEMS,
  dryRun,
  guests,
  list,
  oneMember,
  partialDate,
  peopleCount,
  replacement,
  ROSTER_ONLY,
  rpc,
  season,
  SEASONS,
  summaryText,
  venues,
} from "../fields";

/**
 * What the public site shows and an officer keeps up to date: news, recruiting
 * rounds, seasons and AIKUTHONs. Each operation is one function in aiku-page's
 * ops schema (supabase/migrations/20261222000050_ops_site_writes.sql). Lists
 * replace what is stored; a field left out stays as it is; an empty value
 * ("" or null) clears a field that may be empty.
 */

/** A date that may also be cleared with "". */
const clearableDate = (description: string) =>
  z
    .union([date, z.literal("")])
    .optional()
    .describe(description);

const newsId = z.uuid().describe("소식 id. news_list로 조회합니다.");

const newsKind = z.enum(["award", "notice"]).describe("소식 종류: award(수상), notice(일반 소식).");

const PAPERS_APART = "논문은 publications 영역에서 관리합니다.";

const WINNERS = `관련 회원(수상자 등)의 이름 또는 id 목록. 지정한 순서대로 표시합니다. ${ROSTER_ONLY}`;

const newsFields = {
  venue: z
    .string()
    .optional()
    .describe('수상한 대회 또는 대회의 주최 기관. ""을 지정하면 값을 비웁니다.'),
  people_count: peopleCount(
    "수상 팀의 전체 인원수.",
    "명단에 없는 팀원이 있는 수상에는 항상 지정해야 합니다.",
  ),
  summary: summaryText,
  published_on: partialDate
    .optional()
    .describe(
      `${partialDate.description} 수상은 수상일, 일반 소식은 게시일. news_add에서 생략 시 오늘. ""을 지정하면 날짜를 비웁니다.`,
    ),
  link_url: z
    .string()
    .optional()
    .describe(
      '연결 링크. https://로 시작하는 주소 또는 /contact 형식의 사이트 내부 경로. ""을 지정하면 삭제합니다.',
    ),
  link_label: z
    .string()
    .optional()
    .describe("링크 버튼의 문구. 생략 시 기본 문구 또는 기존 값을 사용합니다."),
};

const recruitingGeneration = z
  .number()
  .int()
  .positive()
  .describe("리크루팅 대상 기수 번호. 예: 9. 리크루팅 회차는 이 번호로 식별합니다.");

const recruitingDays = {
  announced_from: clearableDate(
    '안내 시작일. 이 날짜부터 홈과 Contact에 리크루팅 예정 안내를 표시합니다. 지원 시작일 이전이어야 합니다. 생략하거나 ""을 지정하면 지원 시작일.',
  ),
  opens_on: date.optional().describe("지원 시작일. 한국 시각 00:00부터 적용합니다."),
  closes_on: date.optional().describe("지원 마감일. 한국 시각 23:59까지 적용합니다."),
  results_on: clearableDate(
    '최종 합격자 발표일. 마감 후 홈과 Contact의 안내가 이 날짜까지 남은 날을 표시합니다. 마감일 이후, 안내 종료일 이전이어야 합니다. 생략하면 그대로 두고, ""을 지정하면 비웁니다.',
  ),
  announced_until: clearableDate(
    '안내 종료일. 마감 후 이 날짜까지 리크루팅 마감 안내를 표시합니다. 마감일과 합격자 발표일 이후여야 합니다. 생략하거나 ""을 지정하면 합격자 발표일, 없으면 마감일.',
  ),
  apply_url: z.string().optional().describe("지원서 링크. https://로 시작해야 합니다."),
};

const aikuthonRef = z
  .union([z.string().min(1), z.number().int().positive()])
  .describe("대회의 회차 번호(예: 13), id 또는 정확한 이름. aikuthons_list로 조회합니다.");

const aikuthonFields = {
  edition: z
    .number()
    .int()
    .positive()
    .nullable()
    .optional()
    .describe("회차 번호. kind가 edition이면 필수이며, 회차가 없는 joint 대회는 null."),
  kind: z
    .enum(["edition", "juniorthon", "joint"])
    .optional()
    .describe(
      "대회 종류: edition(정기 AIKUTHON), juniorthon(JUNIORTHON), joint(협업 대회). 기본값 edition.",
    ),
  format: z
    .enum(["datathon", "hackathon"])
    .optional()
    .describe("대회 형식: datathon, hackathon. 기본값 datathon."),
  name: z
    .string()
    .min(1)
    .optional()
    .describe(
      "대회 이름. edition은 생략 시 회차 번호로 생성하며, juniorthon과 joint는 필수입니다.",
    ),
  starts_on: date.optional().describe("시작일(YYYY-MM-DD). 시즌은 이 날짜로 결정됩니다."),
  date_precision: z
    .enum(["day", "month"])
    .optional()
    .describe("날짜의 정밀도: day, month. month이면 starts_on에 해당 월의 1일을 지정합니다."),
  ends_on: clearableDate(
    '종료일(YYYY-MM-DD). 여러 날에 걸친 대회에 지정합니다. ""을 지정하면 값을 비웁니다.',
  ),
  venue: z.string().optional().describe('장소. ""을 지정하면 값을 비웁니다.'),
  mode: z.enum(["offline", "online"]).optional().describe("진행 방식: offline, online."),
  overnight: z.boolean().nullable().optional().describe("무박 진행 여부. 확인되지 않은 경우 null."),
  team_size_min: z
    .number()
    .int()
    .min(1)
    .nullable()
    .optional()
    .describe("팀 최소 인원. 확인되지 않은 경우 null."),
  team_size_max: z
    .number()
    .int()
    .min(1)
    .nullable()
    .optional()
    .describe("팀 최대 인원. 확인되지 않은 경우 null."),
  platform: z
    .string()
    .optional()
    .describe('제출 및 채점 플랫폼. 예: "Kaggle". ""을 지정하면 값을 비웁니다.'),
  task_title: z.string().optional().describe("과제 제목."),
  task_description: z.string().optional().describe("과제 설명."),
  metric: z.string().optional().describe('평가 지표. 예: "F1".'),
  competition_url: z
    .string()
    .optional()
    .describe(
      '공개 대회 페이지의 주소. https://로 시작해야 하며 초대 전용 링크는 지정하지 않습니다. ""을 지정하면 값을 비웁니다.',
    ),
  announced_from: clearableDate(
    '안내 시작일. 이 날부터 홈페이지에 대회를 안내합니다. 신청 시작일(없으면 대회 시작일) 이전이어야 합니다. 생략하거나 ""을 지정하면 그 7일 전으로 간주합니다.',
  ),
  apply_opens_on: clearableDate(
    '참가 신청 시작일. apply_closes_on과 함께 지정하며, 신청을 받지 않으면 둘 다 ""으로 비웁니다.',
  ),
  apply_closes_on: clearableDate("참가 신청 마감일(23:59까지). 대회 시작일 이전이어야 합니다."),
  apply_url: z
    .string()
    .optional()
    .describe(
      '참가 신청 링크. https://로 시작해야 하며 신청 기간과 함께 지정합니다. ""을 지정하면 값을 비웁니다.',
    ),
  announced_until: clearableDate(
    '안내 종료일. 이 날까지 홈페이지에 대회 결과를 안내합니다. 생략하거나 ""을 지정하면 대회 종료일의 7일 뒤로 간주합니다.',
  ),
  tags: replacement(
    "분야 태그 목록. 기존 태그 전체를 대체합니다. 빈 목록 []은 모두 제거합니다.",
  ).optional(),
  tracks: replacement(
    "트랙 이름 목록. 기존 트랙 전체를 대체합니다. 빈 목록 []은 모두 제거합니다.",
  ).optional(),
  co_hosts: replacement(
    "공동 주최 학회 목록. 기존 목록 전체를 대체합니다. 빈 목록 []은 모두 제거합니다.",
  ).optional(),
  supervisors: replacement(
    "주관 기관 목록. 기존 목록 전체를 대체합니다. 빈 목록 []은 모두 제거합니다.",
  ).optional(),
  sponsors: replacement(
    "후원 기관 목록(장소, 상금, 상품). 기존 목록 전체를 대체합니다. 빈 목록 []은 모두 제거합니다.",
  ).optional(),
};

export const siteWriteOps = [
  // News: awards and notices. Papers are ops/publications.ts.
  defineOp({
    name: "news.list",
    summary: `수상과 일반 소식을 종류, 대회 또는 주최 기관, 관련 회원으로 조회합니다. ${PAPERS_APART} ${DATED_ITEMS} 수정하거나 삭제할 소식의 id를 확인할 때도 사용합니다.`,
    capability: "news:read",
    risk: "read",
    input: z.object({
      kind: newsKind.optional().describe(`${newsKind.description} 생략 시 모든 종류.`),
      venues: venues("대회 또는 주최 기관의 이름", '예: "가나다 재단".'),
      member: oneMember
        .optional()
        .describe(`해당 회원이 포함된 소식만 조회합니다. ${oneMember.description}`),
      limit: z.number().int().min(1).max(100).optional().describe("최대 건수. 기본값 20."),
    }),
    rpc: rpc("news_list"),
    examples: ["aiku news list --limit 5", 'aiku news list --kind award --member "홍길동"'],
    requests: ["최근 소식 보여줘", "홍길동 수상 실적 알려줘"],
  }),
  defineOp({
    name: "news.add",
    summary: `수상 또는 일반 소식을 News 페이지에 게시합니다. 홈의 최근 소식에도 표시됩니다. 학회원의 수상은 kind를 award로 지정하고 members에 수상자를 지정합니다. ${PAPERS_APART}`,
    capability: "news:write",
    risk: "low",
    input: z.object({
      kind: newsKind.optional().describe(`${newsKind.description} 기본값 notice.`),
      title: z.string().min(1).describe("소식 제목."),
      ...newsFields,
      members: list(WINNERS).optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("news_add"),
    examples: [
      'aiku news add --title "13회 AIKUTHON 개최" --link-url /aikuthon',
      'aiku news add --kind award --title "AI 경진대회 최우수상" --venue "가나다 재단" --members "홍길동"',
      'aiku news add --kind award --title "가나다 챌린지 2위" --published-on 2024',
    ],
    requests: [
      "'13회 AIKUTHON 개최' 소식 올려줘, 링크는 /aikuthon",
      "홍길동이 AI 경진대회에서 최우수상 받았어, 수상 실적에 추가해줘",
      "2024년 가나다 챌린지 2위도 올려줘, 날짜는 몰라서 연도만",
    ],
  }),
  defineOp({
    name: "news.update",
    summary:
      "소식 하나의 종류, 제목, 대회 또는 주최 기관, 요약, 날짜, 링크, 관련 회원, 전체 인원수를 수정합니다. 지정한 항목만 변경하며, members는 기존 회원 전체를 대체합니다.",
    capability: "news:write",
    risk: "low",
    destructive: true,
    input: z.object({
      news: newsId,
      kind: newsKind.optional(),
      title: z.string().min(1).optional().describe("새 제목."),
      ...newsFields,
      members: replacement(
        `${WINNERS} 기존 목록 전체를 대체합니다. 빈 목록 []은 모두 제거합니다.`,
      ).optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("news_update"),
    examples: [
      'aiku news update --news <news-id> --title "수정한 제목"',
      'aiku news update --news <news-id> --members "홍길동, 이영희" --people-count 4',
    ],
    requests: ["방금 올린 소식 제목에 오타 고쳐줘", "그 수상 소식에 이영희도 넣어줘"],
  }),
  defineOp({
    name: "news.remove",
    summary: "소식을 삭제합니다. 복수 항목을 일괄 삭제할 수 있습니다.",
    capability: "news:write",
    risk: "low",
    destructive: true,
    input: z.object({
      news: list("삭제할 소식 id 목록. news_list로 조회합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("news_remove"),
    examples: ["aiku news remove --news <news-id>"],
    requests: ["작년 소식 두 개 내려줘"],
  }),

  // Recruiting rounds.
  defineOp({
    name: "recruitments.add",
    summary:
      "리크루팅 회차를 생성하여 홈과 Contact에 안내합니다. 날짜는 안내 시작일 ≤ 지원 시작일 ≤ 마감일 ≤ 합격자 발표일 ≤ 안내 종료일을 만족해야 합니다.",
    capability: "recruitments:write",
    risk: "low",
    input: z.object({
      generation: recruitingGeneration,
      ...recruitingDays,
      opens_on: date.describe("지원 시작일. 한국 시각 00:00부터 적용합니다."),
      closes_on: date.describe("지원 마감일. 한국 시각 23:59까지 적용합니다."),
      apply_url: z.string().min(1).describe("지원서 링크. https://로 시작해야 합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("recruitments_add"),
    examples: [
      "aiku recruitments add --generation 10 --opens-on 2027-03-02 --closes-on 2027-03-09 --apply-url https://forms.gle/example",
    ],
    requests: ["10기 리크루팅 3월 2일부터 9일까지, 지원 링크는 https://forms.gle/…"],
  }),
  defineOp({
    name: "recruitments.update",
    summary:
      "리크루팅 회차의 날짜와 지원 링크를 수정합니다. 지정한 항목만 변경합니다. 안내 시작일이 지원 시작일과 같았다면 함께 변경하고, 안내 종료일이 합격자 발표일(없으면 마감일)과 같았다면 함께 변경합니다.",
    capability: "recruitments:write",
    risk: "low",
    input: z.object({
      generation: recruitingGeneration,
      ...recruitingDays,
      dry_run: dryRun,
    }),
    rpc: rpc("recruitments_update"),
    examples: [
      "aiku recruitments update --generation 10 --closes-on 2027-03-12",
      "aiku recruitments update --generation 9 --results-on 2027-01-08",
    ],
    requests: ["10기 리크루팅 마감을 3월 12일로 미뤄줘", "9기 최종 합격자 발표는 1월 8일이야"],
  }),
  defineOp({
    name: "recruitments.remove",
    summary:
      "리크루팅 회차를 삭제합니다. 홈과 Contact의 안내, 지정된 차기 기수의 직책과 차기 기수에 배정된 권한도 함께 제거됩니다. 차기 직책이 지정된 회차는 회장단 이상의 권한이 있어야 삭제할 수 있습니다.",
    capability: "recruitments:write",
    risk: "low",
    destructive: true,
    input: z.object({ generation: recruitingGeneration, dry_run: dryRun }),
    rpc: rpc("recruitments_remove"),
    examples: ["aiku recruitments remove --generation 10"],
    requests: ["잘못 만든 10기 리크루팅 지워줘"],
  }),

  // Seasons.
  defineOp({
    name: "seasons.add",
    summary:
      "시즌을 미리 생성합니다. 기간은 시즌 규칙으로 결정됩니다. winter와 summer는 해당 방학의 OT(kind ot) 날짜에 시작하며, OT를 등록하기 전에는 1월 1일과 7월 1일로 표시됩니다. 1은 3월 1일, 2는 9월 1일에 시작하고, 각 시즌은 다음 시즌 시작 전날에 종료됩니다. 이미 존재하는 시즌은 변경하지 않고 결과에 표시합니다.",
    capability: "seasons:write",
    risk: "low",
    input: z.object({
      seasons: list("생성할 시즌 목록. 예: 27-winter, 27-1, 27-summer, 27-2."),
      dry_run: dryRun,
    }),
    rpc: rpc("seasons_add"),
    examples: ["aiku seasons add --seasons 27-winter,27-1,27-summer,27-2"],
    requests: ["내년 시즌 네 개 만들어 둬"],
  }),

  // AIKUTHONs.
  defineOp({
    name: "aikuthons.list",
    summary:
      "AIKUTHON을 최신순으로 조회합니다. 태그, 트랙, 공동 주최, 후원, 수상팀, 운영진을 포함합니다. aikuthon을 지정하면 해당 대회의 과제 설명까지 조회합니다.",
    capability: "aikuthons:read",
    risk: "read",
    input: z.object({
      season: season.describe(`시즌: ${SEASONS}. 생략 시 모든 시즌.`),
      aikuthon: aikuthonRef.optional(),
    }),
    rpc: rpc("aikuthons_list"),
    examples: ["aiku aikuthons list", "aiku aikuthons list --aikuthon 13"],
    requests: ["13회 AIKUTHON 수상팀 보여줘", "연합 데이터톤 목록"],
  }),
  defineOp({
    name: "aikuthons.add",
    summary:
      "AIKUTHON을 생성합니다. 시즌은 시작일로 결정되며 일정(안내, 참가 신청), 태그, 트랙, 공동 주최, 후원을 함께 지정할 수 있습니다.",
    capability: "aikuthons:write",
    risk: "low",
    input: z.object({ ...aikuthonFields, dry_run: dryRun }),
    rpc: rpc("aikuthons_add"),
    examples: [
      "aiku aikuthons add --edition 14 --starts-on 2027-02-26 --format datathon --mode offline --tags cv",
    ],
    requests: ["14회 AIKUTHON 2027-02-26 오프라인 데이터톤으로 만들어줘, 태그는 CV"],
  }),
  defineOp({
    name: "aikuthons.update",
    summary:
      "AIKUTHON의 정보, 일정(안내, 참가 신청)과 목록(태그, 트랙, 공동 주최, 후원)을 수정합니다. 지정한 항목만 변경합니다.",
    capability: "aikuthons:write",
    risk: "low",
    destructive: true,
    input: z.object({ aikuthon: aikuthonRef, ...aikuthonFields, dry_run: dryRun }),
    rpc: rpc("aikuthons_update"),
    examples: [
      'aiku aikuthons update --aikuthon 13 --venue "하나스퀘어"',
      "aiku aikuthons update --aikuthon 14 --apply-opens-on 2027-02-02 --apply-closes-on 2027-02-15 --apply-url https://forms.gle/example",
    ],
    requests: [
      "13회 장소를 고려대 하나스퀘어로 바꿔줘",
      "13회 후원에 Upstage 넣어줘",
      "14회 참가 신청은 2월 2일부터 15일까지, 링크는 https://forms.gle/example",
    ],
  }),
  defineOp({
    name: "aikuthons.awards_set",
    summary:
      "AIKUTHON의 수상팀 하나와 팀원을 지정합니다. members와 guests가 기존 팀원 전체를 대체하며, 해당 순위에 팀이 없으면 생성합니다. 한 순위에 복수 팀이 수상한 경우 add로 팀을 추가하고, 수정할 때는 team으로 대상 팀을 지정합니다. 상 이름은 prize로 지정합니다. 명단에 없는 참가자는 guests로 지정하며, 이름만 저장하고 unlinked로 반환합니다.",
    capability: "aikuthons:write",
    risk: "low",
    destructive: true,
    input: z.object({
      aikuthon: aikuthonRef,
      rank: z
        .union([z.number().int().min(1).max(3), z.string().min(1)])
        .describe("순위: 1, 2, 3. 메달 색상을 결정하며, 상 이름이 없으면 순위를 표시합니다."),
      prize: z
        .string()
        .optional()
        .describe(
          '해당 순위의 상 이름. 예: "최우수상". 같은 순위의 모든 팀에 적용합니다. ""을 지정하면 삭제하고 순위를 표시합니다.',
        ),
      team: z
        .string()
        .optional()
        .describe("수정하거나 삭제할 팀의 현재 이름. 해당 순위에 팀이 복수인 경우 지정합니다."),
      team_name: z
        .string()
        .optional()
        .describe("팀 이름. 새 팀의 이름 또는 기존 팀의 새 이름. 생략 시 기존 이름을 유지합니다."),
      add: z
        .boolean()
        .optional()
        .describe("해당 순위에 팀을 추가합니다(공동 수상). team_name이 필요합니다."),
      members: replacement(
        '팀원 중 회원의 이름 또는 id 목록. 동명이인은 "홍길동(7)" 형식으로 기수를 지정합니다. 명단에 없는 참가자는 guests로 지정합니다. 수상 기록을 삭제할 때는 생략하고 remove를 사용합니다.',
      ).optional(),
      guests: guests.optional(),
      remove: z.boolean().optional().describe("해당 수상 기록과 팀원을 삭제합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("aikuthons_awards_set"),
    examples: [
      'aiku aikuthons awards-set --aikuthon 13 --rank 1 --team-name "유자" --members "홍길동, 김철수, 이영희"',
      "aiku aikuthons awards-set --aikuthon 13 --rank 3 --remove",
    ],
    requests: [
      "13회 1등은 홍길동, 김철수, 이영희 팀 '유자'",
      "HAIKUTHON 최우수상(2등)에 19팀을 하나 더 넣어줘",
      "13회 3등 상 지워줘",
    ],
  }),
  defineOp({
    name: "aikuthons.organizers_set",
    summary:
      "AIKUTHON 운영진을 지정합니다. members와 guests가 기존 운영진 전체를 대체하며, members에 빈 목록 []을 지정하면 모두 삭제합니다. 명단에 없는 사람은 guests로 지정하며 이름만 저장합니다.",
    capability: "aikuthons:write",
    risk: "low",
    destructive: true,
    input: z.object({
      aikuthon: aikuthonRef,
      members: replacement(
        '운영진 중 회원의 이름 또는 id 목록. 동명이인은 "홍길동(7)" 형식으로 기수를 지정합니다. 명단에 없는 사람은 guests로 지정합니다. 빈 목록 []은 모두 삭제합니다.',
      ).optional(),
      guests: guests.optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("aikuthons_organizers_set"),
    examples: ['aiku aikuthons organizers-set --aikuthon 13 --members "홍길동, 김철수"'],
    requests: ["13회 운영진은 홍길동, 김철수"],
  }),
  defineOp({
    name: "aikuthons.remove",
    summary:
      "AIKUTHON을 수상팀, 운영진, 트랙, 공동 주최, 후원, 태그 연결과 함께 삭제합니다. 캘린더 일정은 유지됩니다.",
    capability: "aikuthons:write",
    risk: "low",
    destructive: true,
    input: z.object({ aikuthon: aikuthonRef, dry_run: dryRun }),
    rpc: rpc("aikuthons_remove"),
    examples: ["aiku aikuthons remove --aikuthon 13 --dry-run"],
    requests: ["잘못 만든 14회 AIKUTHON 지워줘"],
  }),
  defineOp({
    name: "aikuthons.reveal",
    summary:
      "AIKUTHON의 주제(과제, 설명, 평가, 대회 페이지, 분야 태그)를 공개합니다. 공개 전에는 aikuthons:write 권한자만 볼 수 있으며, hide를 지정하면 다시 비공개로 전환합니다.",
    capability: "aikuthons:write",
    risk: "low",
    input: z.object({
      aikuthon: aikuthonRef,
      hide: z.boolean().optional().describe("true이면 공개를 취소하고 다시 비공개로 전환합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("aikuthons_reveal"),
    examples: ["aiku aikuthons reveal --aikuthon 15", "aiku aikuthons reveal --aikuthon 15 --hide"],
    requests: ["15회 주제 공개해줘", "15회 주제 공개 취소해줘"],
  }),
];
