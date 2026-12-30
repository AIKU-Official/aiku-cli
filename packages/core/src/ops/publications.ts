import { z } from "zod";
import { defineOp } from "../define-op";
import {
  DATED_ITEMS,
  dryRun,
  list,
  oneMember,
  partialDate,
  peopleCount,
  replacement,
  ROSTER_ONLY,
  rpc,
  summaryText,
  venues,
  webAddress,
} from "../fields";

/**
 * Members' papers, the site's Publications page. They share the news table with awards
 * and notices, which the home page shows together with them, but are an area of their
 * own: the id of one is never an id of the other (ops/site-writes.ts has news).
 */

const NEWS_APART = "수상과 일반 소식은 news 영역에서 관리합니다.";

const publicationId = z.uuid().describe("논문 id. publications_list로 조회합니다.");

const filters = {
  venues: venues(
    "학회 또는 학술지의 이름",
    '예: "CVPR"은 모든 연도와 트랙의 CVPR, "CVPR 2026"은 "CVPR 2026"과 "CVPR 2026 Highlight"에 해당합니다. "ACL"은 NAACL에 해당하지 않습니다.',
  ),
  member: oneMember
    .optional()
    .describe(`해당 회원이 저자로 포함된 논문만 조회합니다. ${oneMember.description}`),
};

const AUTHORS = `저자 중 회원의 이름 또는 id 목록. author_positions를 지정한 경우 그 순서로, 그 외에는 지정한 순서로 표시합니다. ${ROSTER_ONLY}`;

const fields = {
  venue: z
    .string()
    .optional()
    .describe(
      '논문이 채택된 학회 또는 학술지. 이름, 연도, 트랙 순으로 지정합니다. 예: "EMNLP 2026", "CVPR 2026 Highlight". 사이트는 연도 앞의 이름을 기준으로 논문을 학회별로 분류하며, 학술지는 학회 필터에 포함하지 않습니다. ""을 지정하면 값을 비웁니다.',
    ),
  published_on: partialDate
    .optional()
    .describe(
      `채택일. ${partialDate.description} publications_add에서 생략 시 오늘. ""을 지정하면 날짜를 비웁니다.`,
    ),
  people_count: peopleCount(
    "논문의 전체 저자 수.",
    "명단에 없는 저자가 있는 논문에는 항상 지정해야 합니다.",
  ),
  author_positions: z
    .array(
      z.union([z.string().regex(/^(0|[1-9][0-9]{0,3}\*?)$/), z.number().int().min(0).max(9999)]),
    )
    .optional()
    .describe(
      '각 회원이 몇 저자인지를 나타내는 목록. members와 같은 순서, 같은 개수로 지정합니다. "1"은 단독 제1저자, "1*"는 공동 제1저자입니다. 공동 제1저자는 표기된 위치와 관계없이 모두 "1*"로 지정하고, 논문이 여러 저자를 동등한 제2저자로 명시한 경우에는 "2*"로 지정합니다. 동등 기여 표시가 없는 저자는 저자 목록에 표기된 순번으로 지정합니다. 예: 공동 제1저자 두 명의 다음 저자는 "3". 논문에 별도로 명시된 순서가 있으면 그에 따릅니다. 동등 기여 여부는 논문의 표기(equal contribution)를 확인하여 지정합니다. "0"은 순서를 알 수 없음을 의미하며 기존 값을 비웁니다. 사이트에는 숫자를 표시하지 않으며, 회원 이름을 나열하는 순서로만 사용합니다. members 없이 지정한 경우, *가 없는 값이 중복되거나("0" 제외) people_count보다 큰 값이 있는 경우에는 거부합니다. publications_update에서 members만 지정하면 목록에 남는 회원의 기존 값을 유지합니다.',
    ),
  summary: summaryText,
  link_url: webAddress(
    '논문의 공식 페이지 주소. 사이트에서 논문 제목을 누르면 이 주소가 열립니다. https://로 시작해야 합니다. ""을 지정하면 삭제합니다.',
  ),
  arxiv_url: webAddress(
    '논문의 arXiv 주소. arxiv.org의 주소만 지정할 수 있습니다. 예: https://arxiv.org/abs/<arXiv id>. 사이트에는 아이콘으로 표시됩니다. ""을 지정하면 삭제합니다.',
  ),
  huggingface_url: webAddress(
    '논문의 Hugging Face 주소. huggingface.co의 주소만 지정할 수 있으며, 일반적으로 논문 페이지(https://huggingface.co/papers/<arXiv id>)를 지정합니다. 사이트에는 아이콘으로 표시됩니다. ""을 지정하면 삭제합니다.',
  ),
  github_url: webAddress(
    '논문의 코드 저장소 주소. github.com의 주소만 지정할 수 있습니다. 사이트에는 아이콘으로 표시됩니다. ""을 지정하면 삭제합니다.',
  ),
  project_url: webAddress(
    '저자가 운영하는 논문의 프로젝트 페이지 주소. https://로 시작해야 하며 도메인의 제한은 없습니다. 사이트에는 아이콘으로 표시됩니다. ""을 지정하면 삭제합니다.',
  ),
};

export const publicationsOps = [
  defineOp({
    name: "publications.list",
    summary: `학회원의 논문을 학회 또는 저자로 조회합니다. ${NEWS_APART} ${DATED_ITEMS} venue_name은 venue에서 연도와 트랙을 제외한 학회의 이름이며, 학술지 논문은 비어 있습니다. 수정하거나 삭제할 논문의 id를 확인할 때도 사용합니다.`,
    capability: "publications:read",
    risk: "read",
    input: z.object({
      ...filters,
      limit: z.number().int().min(1).max(100).optional().describe("최대 건수. 기본값 20."),
    }),
    rpc: rpc("publications_list"),
    examples: [
      "aiku publications list --limit 5",
      'aiku publications list --venues "CVPR, ICCV"',
      'aiku publications list --member "홍길동"',
    ],
    requests: [
      "우리 학회원들 논문 뭐 나왔어?",
      "CVPR이랑 ICCV에 나온 논문만 보여줘",
      "홍길동 논문 찾아줘",
    ],
  }),
  defineOp({
    name: "publications.stats",
    summary:
      "논문의 편수를 연도별, 학회별로 집계합니다. years는 첫 해부터 마지막 해까지의 연도별 편수이며 0편인 해도 포함합니다. venues는 학회별 편수와 연도별 편수이며 편수가 많은 순으로 반환합니다. 학회는 연도와 트랙을 제외한 이름(venue_name)으로, 학술지는 venue 전체로 집계합니다. 날짜가 없는 논문은 count에만 포함합니다. 개별 논문은 publications_list로 조회합니다.",
    capability: "publications:read",
    risk: "read",
    input: z.object(filters),
    rpc: rpc("publications_stats"),
    examples: ["aiku publications stats", 'aiku publications stats --venues "CVPR, ICCV"'],
    requests: [
      "우리 논문 연도별로 몇 편이야?",
      "어느 학회에 논문을 제일 많이 냈어?",
      "CVPR 논문 해마다 몇 편씩 나왔어?",
    ],
  }),
  defineOp({
    name: "publications.add",
    summary: `학회원의 논문을 Publications 페이지에 게시합니다. 홈의 최근 소식에도 표시됩니다. ${NEWS_APART}`,
    capability: "publications:write",
    risk: "low",
    input: z.object({
      title: z.string().min(1).describe("논문 제목."),
      ...fields,
      members: list(AUTHORS).optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("publications_add"),
    examples: [
      'aiku publications add --title "Efficient Diffusion for Korean Text" --venue "EMNLP 2026" --published-on 2026-08-20 --members "홍길동, 김철수" --author-positions "1*, 3" --people-count 5 --arxiv-url https://arxiv.org/abs/2608.00000 --huggingface-url https://huggingface.co/papers/2608.00000',
    ],
    requests: [
      "홍길동, 김철수 논문 EMNLP 2026에 붙었어, 저자 5명 중 홍길동이 공동 1저자, 김철수가 3저자야, 올려줘",
      "이 arXiv 논문 홍길동이 쓴 거야, 논문 목록에 추가해줘",
    ],
  }),
  defineOp({
    name: "publications.update",
    summary:
      "논문 하나의 제목, 학회 또는 학술지, 날짜, 요약, 링크, 저자, 저자 순서, 전체 저자 수를 수정합니다. 지정한 항목만 변경하며, members는 기존 회원 전체를 대체합니다.",
    capability: "publications:write",
    risk: "low",
    destructive: true,
    input: z.object({
      publication: publicationId,
      title: z.string().min(1).optional().describe("새 제목."),
      ...fields,
      members: replacement(
        `${AUTHORS} 기존 목록 전체를 대체합니다. 빈 목록 []은 모두 제거합니다.`,
      ).optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("publications_update"),
    examples: [
      'aiku publications update --publication <publication-id> --venue "CVPR 2026 Highlight"',
      "aiku publications update --publication <publication-id> --project-url https://example.com/efficient-diffusion",
    ],
    requests: ["그 논문 저자에 이영희도 넣어줘", "그 논문에 arXiv랑 GitHub 링크도 달아줘"],
  }),
  defineOp({
    name: "publications.remove",
    summary: "논문을 삭제합니다. 복수 항목을 일괄 삭제할 수 있습니다.",
    capability: "publications:write",
    risk: "low",
    destructive: true,
    input: z.object({
      publications: list("삭제할 논문 id 목록. publications_list로 조회합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("publications_remove"),
    examples: ["aiku publications remove --publications <publication-id> --dry-run"],
    requests: ["중복으로 올라간 논문 하나 지워줘"],
  }),
] as const;
