import { z } from "zod";
import { defineOp } from "../define-op";
import {
  date,
  dryRun,
  guests,
  list,
  oneMember,
  partialDate,
  rpc,
  season,
  SEASONS,
} from "../fields";

/**
 * What the public site shows and an officer keeps up to date: news, recruiting
 * rounds, seasons and AIKUTHONs. Each operation is one function in aiku-page's
 * ops schema (supabase/migrations/20261222000050_ops_site_writes.sql). Lists
 * replace what is stored; a field left out stays as it is; an empty value
 * ("" or null) clears a field that may be empty.
 */

/** A list that replaces the stored one; an empty list clears it. */
const replacement = (description: string) =>
  z.union([z.array(z.string().min(1)), z.string()]).describe(description);

/** A date that may also be cleared with "". */
const clearableDate = (description: string) =>
  z
    .union([date, z.literal("")])
    .optional()
    .describe(description);

const newsId = z.uuid().describe("소식 id. news_list로 조회합니다.");

const newsKind = z
  .enum(["paper", "award", "notice"])
  .describe("소식 종류: paper(논문), award(수상), notice(일반 소식).");

/** Where the site shows each kind. */
const NEWS_PAGES =
  "논문(paper)은 Publications 페이지에, 수상(award)과 일반 소식(notice)은 News 페이지에 표시되며, 홈에는 종류와 관계없이 최신 소식이 표시됩니다.";

/** Reading news by venue and by member, asked for alike in a list and in counts. */
const newsFilters = {
  venues: list(
    '학회, 저널 또는 주최 기관의 이름 목록. 하나라도 일치하는 소식을 포함합니다. 대소문자는 구분하지 않으며 venue의 첫 단어부터 단어 단위로 비교합니다. 예: "CVPR"은 모든 연도와 트랙의 CVPR, "CVPR 2026"은 "CVPR 2026"과 "CVPR 2026 Highlight"에 해당합니다. "ACL"은 NAACL에 해당하지 않습니다.',
  ).optional(),
  member: oneMember
    .optional()
    .describe(`해당 회원이 포함된 소식만 조회합니다. ${oneMember.description}`),
};

const NEWS_MEMBERS =
  '관련 회원(논문 저자, 수상자)의 이름 또는 id 목록. 저자 순서(author_positions)가 지정된 논문은 그 순서로, 그 외에는 지정한 순서로 표시합니다. 동명이인은 "홍길동(7)" 형식으로 기수를 지정합니다. 명단에 없는 사람은 지정할 수 없으며, people_count의 전체 인원수에만 포함합니다.';

const newsFields = {
  venue: z
    .string()
    .optional()
    .describe(
      '논문은 채택된 학회 또는 학술지, 수상은 대회의 주최 기관. 논문은 이름, 연도, 트랙 순으로 지정합니다. 예: "EMNLP 2026", "CVPR 2026 Highlight". 사이트는 연도 앞의 이름을 기준으로 논문을 학회별로 분류하며, 학술지는 학회 필터에 포함하지 않습니다. ""을 지정하면 값을 비웁니다.',
    ),
  people_count: z
    .number()
    .int()
    .min(0)
    .max(1000)
    .optional()
    .describe(
      '논문의 전체 저자 수 또는 수상 팀의 전체 인원수. 회원과 명단에 없는 사람을 모두 포함합니다. 명단에 없는 저자가 있는 논문에는 항상 지정해야 합니다. 사이트에는 회원 이름 뒤에 나머지 인원이 "외 N인"으로 표시됩니다. members의 회원 수보다 작은 값은 거부하며, 0을 지정하면 값을 비웁니다.',
    ),
  author_positions: z
    .array(
      z.union([z.string().regex(/^(0|[1-9][0-9]{0,3}\*?)$/), z.number().int().min(0).max(9999)]),
    )
    .optional()
    .describe(
      '논문에서 각 회원이 몇 저자인지를 나타내는 목록. members와 같은 순서, 같은 개수로 지정합니다. "1"은 단독 제1저자, "1*"는 공동 제1저자입니다. 공동 제1저자는 표기된 위치와 관계없이 모두 "1*"로 지정하고, 논문이 여러 저자를 동등한 제2저자로 명시한 경우에는 "2*"로 지정합니다. 동등 기여 표시가 없는 저자는 저자 목록에 표기된 순번으로 지정합니다. 예: 공동 제1저자 두 명의 다음 저자는 "3". 논문에 별도로 명시된 순서가 있으면 그에 따릅니다. 동등 기여 여부는 논문의 표기(equal contribution)를 확인하여 지정합니다. "0"은 순서를 알 수 없음을 의미하며 기존 값을 비웁니다. 논문(paper)에만 사용합니다. 사이트에는 숫자를 표시하지 않으며, 회원 이름을 나열하는 순서로만 사용합니다. members 없이 지정한 경우, *가 없는 값이 중복되거나("0" 제외) people_count보다 큰 값이 있는 경우에는 거부합니다. news_update에서 members만 지정하면 목록에 남는 회원의 기존 값을 유지합니다.',
    ),
  summary: z.string().optional().describe('한두 문장의 요약. ""을 지정하면 값을 비웁니다.'),
  published_on: partialDate
    .optional()
    .describe(
      `${partialDate.description} 논문은 채택일, 수상은 수상일, 일반 소식은 게시일. news_add에서 생략 시 오늘. ""을 지정하면 날짜를 비웁니다.`,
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
  .describe("모집 대상 기수 번호. 예: 9. 모집 회차는 이 번호로 식별합니다.");

const recruitingDays = {
  announced_from: clearableDate(
    '안내 시작일. 이 날짜부터 홈과 Contact에 모집 예정 안내를 표시합니다. 지원 시작일 이전이어야 합니다. 생략하거나 ""을 지정하면 지원 시작일.',
  ),
  opens_on: date.optional().describe("지원 시작일. 한국 시각 00:00부터 적용합니다."),
  closes_on: date.optional().describe("지원 마감일. 한국 시각 23:59까지 적용합니다."),
  announced_until: clearableDate(
    '안내 종료일. 마감 후 이 날짜까지 모집 마감 안내를 표시합니다. 마감일 이후여야 합니다. 생략하거나 ""을 지정하면 마감일.',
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
    .enum(["edition", "joint"])
    .optional()
    .describe("대회 종류: edition(정기), joint(타 학회와의 연합). 기본값 edition."),
  format: z
    .enum(["datathon", "hackathon"])
    .optional()
    .describe("대회 형식: datathon, hackathon. 기본값 datathon."),
  name: z
    .string()
    .min(1)
    .optional()
    .describe("대회 이름. edition은 생략 시 회차 번호로 생성하며, joint는 필수입니다."),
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
  // News.
  defineOp({
    name: "news.list",
    summary: `소식(논문, 수상, 일반 소식)을 종류, 학회 또는 주최 기관, 관련 회원으로 조회합니다. ${NEWS_PAGES} 결과는 날짜의 최신순으로 반환합니다. 연도만 지정된 소식은 같은 해의 날짜가 있는 소식 다음에, 날짜가 없는 소식은 마지막에 위치합니다. published_on은 저장된 형식(연도, 연·월, 연·월·일) 그대로 반환합니다. venue_name은 논문의 venue에서 연도와 트랙을 제외한 학회의 이름이며, 학술지 논문과 다른 종류는 비어 있습니다. count는 조건에 해당하는 전체 건수입니다. 수정하거나 삭제할 소식의 id를 확인할 때도 사용합니다.`,
    capability: "news:read",
    risk: "read",
    input: z.object({
      kind: newsKind.optional().describe(`${newsKind.description} 생략 시 모든 종류.`),
      ...newsFilters,
      limit: z.number().int().min(1).max(100).optional().describe("최대 건수. 기본값 20."),
    }),
    rpc: rpc("news_list"),
    examples: [
      "aiku news list --limit 5",
      "aiku news list --kind paper",
      'aiku news list --kind paper --venues "CVPR, ICCV"',
      'aiku news list --kind award --member "홍길동"',
    ],
    requests: [
      "최근 소식 보여줘",
      "우리 학회원들 논문 뭐 나왔어?",
      "CVPR이랑 ICCV에 나온 논문만 보여줘",
      "홍길동 수상 실적 알려줘",
    ],
  }),
  defineOp({
    name: "news.stats",
    summary:
      "소식의 건수를 연도별, 학회별로 집계합니다. 기본 대상은 논문(paper)입니다. years는 첫 해부터 마지막 해까지의 연도별 건수이며 0건인 해도 포함합니다. venues는 학회별 건수와 연도별 건수이며 건수가 많은 순으로 반환합니다. 학회는 연도와 트랙을 제외한 이름(venue_name)으로, 학술지와 수상(award)의 주최 기관은 venue 전체로 집계합니다. 날짜가 없는 소식은 count에만 포함합니다. 개별 소식은 news_list로 조회합니다.",
    capability: "news:read",
    risk: "read",
    input: z.object({
      kind: newsKind.optional().describe(`${newsKind.description} 기본값 paper.`),
      ...newsFilters,
    }),
    rpc: rpc("news_stats"),
    examples: [
      "aiku news stats",
      'aiku news stats --venues "CVPR, ICCV"',
      'aiku news stats --kind award --member "홍길동"',
    ],
    requests: [
      "우리 논문 연도별로 몇 편이야?",
      "어느 학회에 논문을 제일 많이 냈어?",
      "CVPR 논문 해마다 몇 편씩 나왔어?",
    ],
  }),
  defineOp({
    name: "news.add",
    summary: `사이트에 소식을 게시합니다. ${NEWS_PAGES} 학회원의 논문은 kind를 paper로, 수상은 award로 지정하고 members에 저자 또는 수상자를 지정합니다. 목록에는 날짜의 최신순으로 표시됩니다.`,
    capability: "news:write",
    risk: "low",
    input: z.object({
      kind: newsKind.optional().describe(`${newsKind.description} 기본값 notice.`),
      title: z.string().min(1).describe("소식 제목."),
      ...newsFields,
      members: list(NEWS_MEMBERS).optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("news_add"),
    examples: [
      'aiku news add --title "13회 AIKUTHON 개최" --link-url /aikuthon',
      'aiku news add --kind paper --title "Efficient Diffusion for Korean Text" --venue "EMNLP 2026" --published-on 2026-08-20 --members "홍길동, 김철수" --author-positions "1*, 3" --people-count 5',
      'aiku news add --kind award --title "AI 경진대회 최우수상" --venue "가나다 재단" --members "홍길동"',
      'aiku news add --kind award --title "가나다 챌린지 2위" --published-on 2024',
    ],
    requests: [
      "'13회 AIKUTHON 개최' 소식 올려줘, 링크는 /aikuthon",
      "홍길동, 김철수 논문 EMNLP 2026에 붙었어, 저자 5명 중 홍길동이 공동 1저자, 김철수가 3저자야, 소식에 올려줘",
      "홍길동이 AI 경진대회에서 최우수상 받았어, 수상 실적에 추가해줘",
      "2024년 가나다 챌린지 2위도 올려줘, 날짜는 몰라서 연도만",
    ],
  }),
  defineOp({
    name: "news.update",
    summary:
      "소식 하나의 종류, 제목, 학회 또는 주최 기관, 요약, 날짜, 링크, 관련 회원, 저자 순서, 전체 인원수를 수정합니다. 지정한 항목만 변경하며, members는 기존 회원 전체를 대체합니다.",
    capability: "news:write",
    risk: "low",
    input: z.object({
      news: newsId,
      kind: newsKind.optional(),
      title: z.string().min(1).optional().describe("새 제목."),
      ...newsFields,
      members: replacement(
        `${NEWS_MEMBERS} 기존 목록 전체를 대체합니다. 빈 목록 []은 모두 제거합니다.`,
      ).optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("news_update"),
    examples: [
      'aiku news update --news <news-id> --title "수정한 제목"',
      'aiku news update --news <news-id> --venue "ACL 2026" --members "홍길동, 이영희"',
    ],
    requests: ["방금 올린 소식 제목에 오타 고쳐줘", "그 논문 저자에 이영희도 넣어줘"],
  }),
  defineOp({
    name: "news.remove",
    summary: "소식을 삭제합니다. 복수 항목을 일괄 삭제할 수 있습니다.",
    capability: "news:write",
    risk: "low",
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
      "모집 회차를 생성하여 홈과 Contact에 안내합니다. 날짜는 안내 시작일 ≤ 지원 시작일 ≤ 마감일 ≤ 안내 종료일을 만족해야 합니다.",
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
    requests: ["10기 모집 3월 2일부터 9일까지, 지원 링크는 https://forms.gle/…"],
  }),
  defineOp({
    name: "recruitments.update",
    summary:
      "모집 회차의 날짜와 지원 링크를 수정합니다. 지정한 항목만 변경합니다. 안내 시작일과 종료일이 지원 시작일, 마감일과 같았다면 함께 변경합니다.",
    capability: "recruitments:write",
    risk: "low",
    input: z.object({
      generation: recruitingGeneration,
      ...recruitingDays,
      dry_run: dryRun,
    }),
    rpc: rpc("recruitments_update"),
    examples: ["aiku recruitments update --generation 10 --closes-on 2027-03-12"],
    requests: ["10기 모집 마감을 3월 12일로 미뤄줘"],
  }),
  defineOp({
    name: "recruitments.remove",
    summary: "모집 회차를 삭제합니다. 홈과 Contact의 안내도 함께 제거됩니다.",
    capability: "recruitments:write",
    risk: "low",
    input: z.object({ generation: recruitingGeneration, dry_run: dryRun }),
    rpc: rpc("recruitments_remove"),
    examples: ["aiku recruitments remove --generation 10"],
    requests: ["잘못 만든 10기 모집 지워줘"],
  }),

  // Seasons.
  defineOp({
    name: "seasons.add",
    summary:
      "시즌을 미리 생성합니다. 기간은 시즌 규칙(winter 1-2월, 1 3-6월, summer 7-8월, 2 9-12월)으로 결정됩니다. 이미 존재하는 시즌은 변경하지 않고 결과에 표시합니다.",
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
      "AIKUTHON을 생성합니다. 시즌은 시작일로 결정되며 태그, 트랙, 공동 주최, 후원을 함께 지정할 수 있습니다. 포스터와 로고는 사이트에서 등록합니다.",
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
      "AIKUTHON의 정보와 목록(태그, 트랙, 공동 주최, 후원)을 수정합니다. 지정한 항목만 변경합니다.",
    capability: "aikuthons:write",
    risk: "low",
    input: z.object({ aikuthon: aikuthonRef, ...aikuthonFields, dry_run: dryRun }),
    rpc: rpc("aikuthons_update"),
    examples: ['aiku aikuthons update --aikuthon 13 --venue "하나스퀘어"'],
    requests: ["13회 장소를 고려대 하나스퀘어로 바꿔줘", "13회 후원에 Upstage 넣어줘"],
  }),
  defineOp({
    name: "aikuthons.awards_set",
    summary:
      "AIKUTHON의 수상팀 하나와 팀원을 지정합니다. members와 guests가 기존 팀원 전체를 대체하며, 해당 순위에 팀이 없으면 생성합니다. 한 순위에 복수 팀이 수상한 경우 add로 팀을 추가하고, 수정할 때는 team으로 대상 팀을 지정합니다. 상 이름은 prize로 지정합니다. 명단에 없는 참가자는 guests로 지정하며, 이름만 저장하고 unlinked로 반환합니다.",
    capability: "aikuthons:write",
    risk: "low",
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
];
