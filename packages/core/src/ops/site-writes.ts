import { z } from "zod";
import { defineOp } from "../define-op";
import { date, dryRun, guests, list, rpc, season } from "../fields";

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

const newsId = z.uuid().describe("소식 id. news_list에서 얻습니다.");

const newsFields = {
  summary: z.string().optional().describe("본문 요약 한두 문장. 빈 값이면 비웁니다."),
  published_on: clearableDate('게시일. 2026-12-22처럼. news_add에서 빼면 오늘, ""이면 날짜 없음.'),
  link_url: z
    .string()
    .optional()
    .describe(
      '더 보기 링크: https://로 시작하는 주소나 /contact처럼 사이트 안 경로. ""이면 링크를 없앱니다.',
    ),
  link_label: z.string().optional().describe("링크 버튼 글자. 빼면 '보기'(또는 지금 값)."),
};

const recruitingGeneration = z
  .number()
  .int()
  .positive()
  .describe("모집하는 기수 번호. 9기 모집이면 9. 모집 회차는 이 번호로 찾습니다.");

const recruitingDays = {
  announced_from: clearableDate(
    "안내 시작일: 이날부터 홈과 Contact에 '곧 모집' 안내가 뜹니다. 지원 시작일보다 늦을 수 없습니다. 빼거나 \"\"이면 지원 시작일.",
  ),
  opens_on: date.optional().describe("지원 시작일(한국 시각 0시부터)."),
  closes_on: date.optional().describe("지원 마감일(그날 23:59까지)."),
  announced_until: clearableDate(
    "안내 종료일: 마감 뒤 이날까지 '모집 마감' 안내가 남습니다. 마감일보다 이를 수 없습니다. 빼거나 \"\"이면 마감일.",
  ),
  apply_url: z.string().optional().describe("지원서 링크, https://로 시작."),
};

const aikuthonRef = z
  .union([z.string().min(1), z.number().int().positive()])
  .describe(
    '대회: id, 회차 번호(13 또는 "제13회"), 또는 정확한 이름. aikuthons_list에서 찾습니다.',
  );

const aikuthonFields = {
  edition: z
    .number()
    .int()
    .positive()
    .nullable()
    .optional()
    .describe("회차 번호. 정기 대회(kind edition)는 꼭 있어야 하고, 회차 없는 연합 대회는 null."),
  kind: z
    .string()
    .optional()
    .describe("종류: edition(정기) 또는 joint(연합, 다른 학회와 함께 연 대회). 기본은 edition."),
  format: z
    .string()
    .optional()
    .describe("형식: datathon(데이터톤) 또는 hackathon(해커톤). 기본은 datathon."),
  name: z
    .string()
    .min(1)
    .optional()
    .describe("대회 이름. 정기 대회에서 빼면 '제N회 AIKUTHON'. 연합 대회는 꼭 주세요."),
  starts_on: date.optional().describe("시작일. 이 날짜로 시즌이 정해집니다."),
  date_precision: z
    .string()
    .optional()
    .describe("날짜를 얼마나 아는지: day(일까지) 또는 month(달만, 그러면 starts_on은 그달 1일)."),
  ends_on: clearableDate('종료일(여러 날 열렸을 때). ""이면 비웁니다.'),
  venue: z.string().optional().describe("장소. 빈 값이면 비웁니다."),
  mode: z.string().optional().describe("진행 방식: offline(오프라인) 또는 online(온라인)."),
  overnight: z.boolean().nullable().optional().describe("무박으로 진행했는지. 모르면 null."),
  team_size_min: z
    .number()
    .int()
    .min(1)
    .nullable()
    .optional()
    .describe("팀 최소 인원. 모르면 null."),
  team_size_max: z
    .number()
    .int()
    .min(1)
    .nullable()
    .optional()
    .describe("팀 최대 인원. 모르면 null."),
  platform: z.string().optional().describe("제출하고 채점한 곳(예: Kaggle). 빈 값이면 비웁니다."),
  task_title: z.string().optional().describe("과제 제목."),
  task_description: z.string().optional().describe("과제 설명."),
  metric: z.string().optional().describe("평가 지표(예: F1)."),
  competition_url: z
    .string()
    .optional()
    .describe(
      '공개된 대회 페이지, https://로 시작. 초대 전용 링크는 넣지 않습니다. ""이면 비웁니다.',
    ),
  tags: replacement(
    "분야 태그 목록. 주면 지금 태그를 이 목록으로 바꿉니다. 빈 목록 []이면 모두 뗍니다.",
  ).optional(),
  tracks: replacement(
    "트랙 이름 목록. 주면 지금 트랙을 이 목록으로 바꿉니다. 빈 목록 []이면 모두 지웁니다.",
  ).optional(),
  co_hosts: replacement(
    "AIKU와 함께 주최한 학회 목록(주최). 주면 지금 목록을 이 목록으로 바꿉니다. 빈 목록 []이면 모두 지웁니다.",
  ).optional(),
  supervisors: replacement(
    "주관한 기관 목록(예: 고려대학교 AI중심대학사업단). 주면 지금 목록을 이 목록으로 바꿉니다. 빈 목록 []이면 모두 지웁니다.",
  ).optional(),
  sponsors: replacement(
    "후원(장소, 상금, 상품) 기관 목록. 주면 지금 후원을 이 목록으로 바꿉니다. 빈 목록 []이면 모두 지웁니다.",
  ).optional(),
};

export const siteWriteOps = [
  // News.
  defineOp({
    name: "news.list",
    summary: "홈에 보이는 소식을 최신순으로 봅니다. 고치거나 지울 소식의 id를 찾을 때 씁니다.",
    capability: "news:read",
    risk: "read",
    input: z.object({
      limit: z.number().int().min(1).max(100).optional().describe("몇 건까지. 기본 20."),
    }),
    rpc: rpc("news_list"),
    examples: ["최근 소식 보여줘"],
  }),
  defineOp({
    name: "news.add",
    summary: "홈에 소식을 올립니다. 새 소식이 맨 앞에 옵니다.",
    capability: "news:write",
    risk: "low",
    input: z.object({
      title: z.string().min(1).describe("소식 제목."),
      ...newsFields,
      dry_run: dryRun,
    }),
    rpc: rpc("news_add"),
    examples: ["'13회 AIKUTHON 개최' 소식 올려줘, 링크는 /aikuthon"],
  }),
  defineOp({
    name: "news.update",
    summary: "소식 하나의 제목, 요약, 게시일, 링크 중 준 것만 고칩니다.",
    capability: "news:write",
    risk: "low",
    input: z.object({
      news: newsId,
      title: z.string().min(1).optional().describe("새 제목."),
      ...newsFields,
      dry_run: dryRun,
    }),
    rpc: rpc("news_update"),
    examples: ["방금 올린 소식 제목에 오타 고쳐줘"],
  }),
  defineOp({
    name: "news.remove",
    summary: "소식을 지웁니다. 여러 개를 한 번에 지울 수 있습니다.",
    capability: "news:write",
    risk: "low",
    input: z.object({
      news: list("지울 소식 id 목록(하나여도 됩니다). news_list에서 얻습니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("news_remove"),
    examples: ["작년 소식 두 개 내려줘"],
  }),

  // Recruiting rounds.
  defineOp({
    name: "recruitments.add",
    summary:
      "모집 회차를 만듭니다. 안내 시작일 ≤ 지원 시작일 ≤ 마감일 ≤ 안내 종료일 순서여야 하고, 홈과 Contact에 안내됩니다.",
    capability: "recruitments:write",
    risk: "low",
    input: z.object({
      generation: recruitingGeneration,
      ...recruitingDays,
      opens_on: date.describe("지원 시작일(한국 시각 0시부터)."),
      closes_on: date.describe("지원 마감일(그날 23:59까지)."),
      apply_url: z.string().min(1).describe("지원서 링크, https://로 시작."),
      dry_run: dryRun,
    }),
    rpc: rpc("recruitments_add"),
    examples: ["10기 모집 3월 2일부터 9일까지, 지원 링크는 https://forms.gle/…"],
  }),
  defineOp({
    name: "recruitments.update",
    summary:
      "모집 회차의 날짜나 지원 링크 중 준 것만 고칩니다. 안내 시작·종료일이 지원 시작·마감일과 같았다면 함께 옮겨집니다.",
    capability: "recruitments:write",
    risk: "low",
    input: z.object({
      generation: recruitingGeneration,
      ...recruitingDays,
      dry_run: dryRun,
    }),
    rpc: rpc("recruitments_update"),
    examples: ["10기 모집 마감을 3월 12일로 미뤄줘"],
  }),
  defineOp({
    name: "recruitments.remove",
    summary: "모집 회차를 지웁니다. 홈과 Contact의 안내도 사라집니다.",
    capability: "recruitments:write",
    risk: "low",
    input: z.object({ generation: recruitingGeneration, dry_run: dryRun }),
    rpc: rpc("recruitments_remove"),
    examples: ["잘못 만든 10기 모집 지워줘"],
  }),

  // Seasons.
  defineOp({
    name: "seasons.add",
    summary:
      "시즌을 미리 만듭니다. 기간은 시즌 규칙으로 정해지고(겨울 1–2월, 1 3–6월, 여름 7–8월, 2 9–12월), 이미 있는 시즌은 건드리지 않고 알려 줍니다.",
    capability: "seasons:write",
    risk: "low",
    input: z.object({
      seasons: list("만들 시즌 목록: 27-겨울, 27-1, 27-여름, 27-2 (27-W, 2027-S도 됩니다)."),
      dry_run: dryRun,
    }),
    rpc: rpc("seasons_add"),
    examples: ["내년 시즌 네 개 만들어 둬"],
  }),

  // AIKUTHONs.
  defineOp({
    name: "aikuthons.list",
    summary:
      "AIKUTHON을 최신순으로 봅니다: 태그, 트랙, 공동 주최·후원, 수상팀, 운영진까지. aikuthon을 주면 그 대회 하나를 과제 설명까지 봅니다.",
    capability: "aikuthons:read",
    risk: "read",
    input: z.object({
      season: season.describe("이 시즌의 대회만. 빼면 모든 시즌."),
      aikuthon: aikuthonRef.optional(),
    }),
    rpc: rpc("aikuthons_list"),
    examples: ["13회 AIKUTHON 수상팀 보여줘", "연합 데이터톤 목록"],
  }),
  defineOp({
    name: "aikuthons.add",
    summary:
      "AIKUTHON을 만듭니다. 시즌은 시작일로 정해지고, 태그·트랙·공동 주최·후원도 함께 넣을 수 있습니다. 포스터와 로고는 사이트에서 올립니다.",
    capability: "aikuthons:write",
    risk: "low",
    input: z.object({ ...aikuthonFields, dry_run: dryRun }),
    rpc: rpc("aikuthons_add"),
    examples: ["14회 AIKUTHON 2027-02-26 오프라인 데이터톤으로 만들어줘, 태그는 CV"],
  }),
  defineOp({
    name: "aikuthons.update",
    summary: "AIKUTHON의 정보나 목록(태그, 트랙, 공동 주최, 후원) 중 준 것만 고칩니다.",
    capability: "aikuthons:write",
    risk: "low",
    input: z.object({ aikuthon: aikuthonRef, ...aikuthonFields, dry_run: dryRun }),
    rpc: rpc("aikuthons_update"),
    examples: ["13회 장소를 고려대 하나스퀘어로 바꿔줘", "13회 후원에 Upstage 넣어줘"],
  }),
  defineOp({
    name: "aikuthons.awards_set",
    summary:
      "AIKUTHON의 수상 팀 하나와 그 팀원을 정합니다. members와 guests가 지금 팀원을 대신하고, 그 순위에 팀이 없으면 만듭니다. 한 순위에 여러 팀이 상을 받았으면(최우수상 3팀 등) add로 팀을 더 넣고, 바꿀 때는 team으로 어느 팀인지 고릅니다. 상 이름(대상, 최우수상)은 prize에 줍니다. 명단에 없는 사람(다른 학교·학회 참가자 등)은 guests에 넣으면 이름으로만 남고 unlinked로 알려 줍니다.",
    capability: "aikuthons:write",
    risk: "low",
    input: z.object({
      aikuthon: aikuthonRef,
      rank: z
        .union([z.number().int().min(1).max(3), z.string().min(1)])
        .describe(
          '순위: 1, 2, 3 ("1등"도 됩니다). 메달 색을 정하고, 상 이름이 없으면 "1등"처럼 보입니다.',
        ),
      prize: z
        .string()
        .optional()
        .describe(
          '이 순위의 상 이름(예: 대상, 최우수상). 같은 순위의 팀 모두에 붙습니다. ""이면 "1등"처럼 순위로 부릅니다.',
        ),
      team: z
        .string()
        .optional()
        .describe("바꾸거나 지울 팀의 지금 이름. 그 순위에 팀이 여럿일 때 줍니다."),
      team_name: z
        .string()
        .optional()
        .describe("팀 이름. 새 팀이면 그 이름, 있는 팀이면 새 이름. 빼면 지금 이름을 둡니다."),
      add: z
        .boolean()
        .optional()
        .describe("true면 그 순위에 팀을 하나 더 넣습니다(공동 수상). team_name이 필요합니다."),
      members: replacement(
        '팀원 중 회원: 이름이나 id. 같은 이름의 회원이 여럿이면 "이찬(7)"처럼 기수를 붙입니다. 명단에 없는 이름은 거절되니 guests에 넣으세요. 상을 없앨 때는 빼고 remove를 씁니다.',
      ).optional(),
      guests: guests.optional(),
      remove: z.boolean().optional().describe("true면 이 상과 팀원을 지웁니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("aikuthons_awards_set"),
    examples: [
      "13회 1등은 김용주, 이찬, 박서연 팀 '유자'",
      "HAIKUTHON 최우수상(2등)에 19팀을 하나 더 넣어줘",
      "13회 3등 상 지워줘",
    ],
  }),
  defineOp({
    name: "aikuthons.organizers_set",
    summary:
      "AIKUTHON 운영진을 정합니다. members와 guests가 지금 운영진을 대신하고, members가 빈 목록 []이면 모두 지웁니다. 명단에 없는 사람은 guests에 넣으면 이름으로만 남습니다.",
    capability: "aikuthons:write",
    risk: "low",
    input: z.object({
      aikuthon: aikuthonRef,
      members: replacement(
        '운영진 중 회원: 이름이나 id. 같은 이름의 회원이 여럿이면 "이찬(7)"처럼 기수를 붙입니다. 명단에 없는 이름은 거절되니 guests에 넣으세요. 빈 목록 []이면 모두 지웁니다.',
      ).optional(),
      guests: guests.optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("aikuthons_organizers_set"),
    examples: ["13회 운영진은 이찬, 김용주"],
  }),
];
