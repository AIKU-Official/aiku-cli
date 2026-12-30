import { z } from "zod";
import { defineOp } from "../define-op";
import {
  dryRun,
  guests,
  kind,
  list,
  number,
  PROGRAMS,
  replacement,
  rpc,
  season,
  SEASONS,
  uploadItem,
  webAddress,
} from "../fields";

/**
 * Writing the site's content: the talks of a program session, projects and
 * their participants, and the field tags both use. People are roster members
 * ("홍길동", "홍길동(7)", or an id); anyone not on the roster is given apart, as a
 * guest, and kept as a plain name. Files (a talk's PDFs, a project's slides and
 * pictures) go through talks.files_add and projects.files_set: a dry run gives a
 * signed URL per file, the client PUTs the file there, and the same call with
 * each item's `path` keeps it.
 */

/** One id, or several as a list or as one string split by commas. */
const ids = (description: string) =>
  z.union([z.array(z.uuid()).min(1), z.string().min(1)]).describe(description);

/** The session a talk belongs to: its id, or its season, kind and number. */
const sessionRef = {
  session: z
    .uuid()
    .optional()
    .describe(
      "회차 id. sessions_list로 조회합니다. season, kind, number와 함께 사용할 수 없습니다.",
    ),
  season,
  kind: kind.describe(`프로그램의 코드: ${PROGRAMS}.`),
  number,
};

const talkTitle = z.string().max(200).describe("발표 제목. 최대 200자.");
const keywords = z
  .union([z.array(z.string().min(1).max(40)).max(8), z.string()])
  .describe(
    '키워드 목록. 배열 또는 쉼표로 구분한 문자열 "a, b". 최대 8개, 항목당 최대 40자. 중복은 제거합니다.',
  );
const track = z
  .string()
  .describe(
    "트랙의 약어: cv, nlp, rl. 트랙이 있는 회차(26-summer 이후의 momentum)에는 필수이며, 트랙이 없는 회차에는 지정할 수 없습니다.",
  );
const speakers = list(
  '발표자의 회원 이름 또는 id 목록. 동명이인은 "홍길동(7)" 형식으로 기수를 지정합니다. 명단에 없는 사람은 guests로 지정합니다.',
);
const force = z
  .boolean()
  .optional()
  .describe(
    "연결된 데이터(발표자료와 사진 파일, 태그 연결)를 함께 삭제합니다. 파일은 야간 저장소 정리 작업에서 삭제되며, 이후에는 복구할 수 없습니다.",
  );

/** How an agent sends files, said once for every operation that takes them. */
const UPLOAD_STEPS =
  "파일 업로드 절차: (1) dry_run true로 파일별 name과 bytes를 전달하면 uploads에 파일별 url, content_type, path를 반환합니다. (2) 각 파일을 해당 url로 PUT합니다(헤더 content-type, content-length). (3) 동일한 인자에 path를 추가하고 dry_run false로 다시 실행하면 저장됩니다.";

const projectFields = {
  one_line: z.string().max(300).optional().describe("한 줄 소개."),
  markdown: z.string().optional().describe("본문(Markdown)."),
  github_url: webAddress('GitHub 등의 링크. https://로 시작해야 합니다. ""을 지정하면 삭제합니다.'),
  award_rank: z
    .number()
    .int()
    .min(1)
    .max(3)
    .nullable()
    .optional()
    .describe(
      "우수 프로젝트 등수: 1, 2, 3. null은 등수를 삭제합니다. 등수는 참여자의 활동 점수에 반영되므로 활동 점수 권한(회장단)이 필요합니다.",
    ),
  leads: list(
    "참여자 중 팀장의 이름 목록. 기존 팀장 전체를 대체하며, 한 명 이상 지정해야 합니다.",
  ).optional(),
};

/** Talks of program sessions, projects and field tags, written by officers. */
export const contentWriteOps = [
  defineOp({
    name: "talks.list",
    summary:
      "회차의 발표 목록(id, 제목, 키워드, 트랙, 발표자, 발표자료의 id, 이름, 크기)을 조회합니다. number를 생략하면 해당 시즌의 모든 회차를 조회합니다.",
    capability: "sessions:read",
    risk: "read",
    input: z.object(sessionRef),
    rpc: rpc("talks_list"),
    examples: [
      "aiku talks list --season 26-2 --kind seminar --number 12",
      "aiku talks list --kind momentum",
    ],
    requests: ["26-2 세미나 12회 발표 목록", "이번 시즌 시니어 모멘텀 발표 전부"],
  }),
  defineOp({
    name: "talks.add",
    summary:
      "회차에 발표를 추가합니다. each를 지정하면 발표자마다 빈 발표를 하나씩 생성하며, 내용은 발표자가 사이트에서 등록합니다.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      ...sessionRef,
      speakers: speakers.optional(),
      guests: guests.optional(),
      each: z
        .boolean()
        .optional()
        .describe(
          "발표자마다 발표를 하나씩 생성합니다. title, keywords와 함께 사용할 수 없습니다.",
        ),
      title: talkTitle.optional(),
      keywords: keywords.optional(),
      track: track.optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("talks_add"),
    examples: [
      'aiku talks add --season 26-2 --kind seminar --number 12 --speakers "홍길동" --title "Diffusion 입문"',
      'aiku talks add --season 26-summer --kind momentum --number 3 --track nlp --speakers "홍길동, 김철수" --each',
    ],
    requests: [
      "26-2 세미나 12회에 홍길동 발표 추가, 제목은 Diffusion 입문",
      "세미나 13회 발표자 홍길동, 김철수, 이영희 한 명씩 추가",
      "26-여름 시니어 모멘텀 3회 NLP 트랙에 홍길동 발표 추가",
    ],
  }),
  defineOp({
    name: "talks.update",
    summary:
      "발표를 수정합니다. 복수 발표(talks)에는 키워드와 트랙만 일괄 적용할 수 있고, 제목과 발표자는 발표 하나(talk)에만 적용할 수 있습니다. speakers와 guests는 기존 발표자 전체를 대체합니다.",
    capability: "sessions:write",
    risk: "low",
    destructive: true,
    input: z.object({
      talk: z.uuid().optional().describe("발표 id. talks_list로 조회합니다."),
      talks: ids("발표 id 목록. 키워드 또는 트랙을 일괄 변경할 때 지정합니다.").optional(),
      title: talkTitle.optional(),
      keywords: keywords.optional().describe("새 키워드 목록. 빈 목록 []은 모두 삭제합니다."),
      track: track.optional(),
      speakers: speakers
        .optional()
        .describe("새 발표자(회원) 목록. guests와 함께 기존 발표자 전체를 대체합니다."),
      guests: guests.optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("talks_update"),
    examples: [
      'aiku talks update --talk <talk-id> --title "Diffusion 입문"',
      "aiku talks update --talks <talk-id>,<talk-id> --track rl",
    ],
    requests: ["그 발표 제목을 Diffusion 입문으로 바꿔줘", "이 발표 두 개 RL 트랙으로 옮겨줘"],
  }),
  defineOp({
    name: "talks.remove",
    summary: "발표를 삭제합니다. 발표자료가 있는 발표는 force를 지정해야 합니다.",
    capability: "sessions:write",
    risk: "low",
    destructive: true,
    input: z.object({
      talk: z.uuid().optional().describe("삭제할 발표 id."),
      talks: ids("삭제할 발표 id 목록. talks_list로 조회합니다.").optional(),
      force,
      dry_run: dryRun,
    }),
    rpc: rpc("talks_remove"),
    examples: ["aiku talks remove --talk <talk-id> --dry-run"],
    requests: ["세미나 12회에 잘못 넣은 발표 지워줘"],
  }),
  defineOp({
    name: "talks.files_add",
    summary: `발표에 발표자료(PDF)를 추가합니다. 발표당 최대 5개까지 추가할 수 있으며, 발표자가 사이트에서 직접 등록할 때는 1개로 제한됩니다. ${UPLOAD_STEPS}`,
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      talk: z.uuid().describe("발표 id. talks_list로 조회합니다."),
      files: z
        .array(uploadItem("업로드할 PDF."))
        .min(1)
        .describe("업로드할 PDF 목록. 파일별 name, bytes(저장 시 path 포함)."),
      dry_run: dryRun,
    }),
    rpc: rpc("talks_files_add"),
    uploads: [{ arg: "files", many: true, kind: "pdf" }],
    examples: ["aiku talks files-add --talk <talk-id> --files slides.pdf appendix.pdf"],
    requests: ["세미나 12회 홍길동 발표에 slides.pdf 올려줘"],
  }),
  defineOp({
    name: "talks.files_remove",
    summary:
      "발표에서 발표자료를 제거합니다. 파일은 talks_list의 files에 포함된 id 또는 이름으로 지정합니다. 파일은 야간 저장소 정리 작업에서 삭제되며, 제거 후 하루 이내에는 history_undo로 되돌릴 수 있습니다.",
    capability: "sessions:write",
    risk: "low",
    destructive: true,
    input: z.object({
      talk: z.uuid().describe("발표 id. talks_list로 조회합니다."),
      files: list("제거할 파일의 id 또는 이름 목록. 이름이 중복되면 id로 지정합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("talks_files_remove"),
    examples: ["aiku talks files-remove --talk <talk-id> --files draft.pdf"],
    requests: ["그 발표에서 잘못 올린 draft.pdf 빼줘"],
  }),
  defineOp({
    name: "projects.files_set",
    summary: `프로젝트의 발표자료(PDF)와 사진을 변경합니다. presentation은 발표자료를 교체하고(null은 삭제), images_add는 사진을 추가하며, images_remove는 projects_get의 image_paths에 포함된 사진을 제거합니다. ${UPLOAD_STEPS}`,
    capability: "projects:write",
    risk: "low",
    destructive: true,
    input: z.object({
      project: z.uuid().describe("프로젝트 id. projects_list로 조회합니다."),
      presentation: uploadItem(
        "새 발표자료(PDF). name, bytes(저장 시 path 포함). 기존 발표자료를 교체합니다.",
      )
        .nullable()
        .optional()
        .describe(
          "새 발표자료(PDF). name, bytes(저장 시 path 포함). null은 발표자료를 삭제합니다.",
        ),
      images_add: z
        .array(uploadItem("추가할 사진."))
        .optional()
        .describe(
          "추가할 사진 목록(gif, jpeg, jpg, png, webp). 파일별 name, bytes(저장 시 path 포함).",
        ),
      images_remove: list(
        "제거할 사진의 키 목록. projects_get의 image_paths로 조회합니다.",
      ).optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("projects_files_set"),
    uploads: [
      { arg: "presentation", many: false, kind: "pdf" },
      { arg: "images_add", many: true, kind: "image" },
    ],
    examples: [
      "aiku projects files-set --project <project-id> --presentation final.pdf",
      "aiku projects files-set --project <project-id> --images-add demo.png team.jpg",
    ],
    requests: ["그 프로젝트 발표자료를 final.pdf로 바꿔줘", "프로젝트에 사진 두 장 추가해줘"],
  }),
  defineOp({
    name: "projects.add",
    summary:
      "프로젝트를 추가합니다. 시즌, 제목, 소개, 링크, 참여자(members, guests), 팀장, 태그, 등수를 지정합니다. 발표자료와 사진은 생성 후 projects_files_set으로 업로드합니다.",
    capability: "projects:write",
    risk: "low",
    input: z.object({
      season: z.string().min(1).describe(`프로젝트의 시즌: ${SEASONS}.`),
      title: z.string().min(1).describe("프로젝트 제목."),
      ...projectFields,
      members: list(
        '참여자의 회원 이름 또는 id 목록. 동명이인은 "홍길동(7)" 형식으로 기수를 지정합니다. 명단에 없는 사람은 guests로 지정합니다.',
      ).optional(),
      guests: guests.optional(),
      tags: list(
        "분야 태그 목록. 기존 태그는 대소문자를 구분하지 않고 이름 또는 약어로 식별하며, 존재하지 않는 이름은 새 태그로 생성합니다.",
      ).optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("projects_add"),
    examples: [
      'aiku projects add --season 26-1 --title "프로젝트 제목" --members "홍길동, 김철수" --leads "홍길동" --tags nlp,llm',
    ],
    requests: [
      "26-1 프로젝트 추가: 제목 X, 참여자 홍길동(팀장), 김철수, 태그 NLP, LLM",
      "YBIGTA 참가자 홍길동도 넣어서 프로젝트 등록해줘",
    ],
  }),
  defineOp({
    name: "projects.update",
    summary:
      "프로젝트를 수정합니다. 복수 프로젝트(projects)에는 시즌과 태그만 일괄 적용할 수 있고, 나머지는 하나(project)에만 적용할 수 있습니다. members와 guests는 참여자 전체를, tags는 태그 전체를 대체하며, add_와 remove_ 인자는 개별 항목을 추가하거나 제거합니다.",
    capability: "projects:write",
    risk: "low",
    destructive: true,
    input: z.object({
      project: z.uuid().optional().describe("프로젝트 id. projects_list로 조회합니다."),
      projects: ids("프로젝트 id 목록. 시즌 또는 태그를 일괄 변경할 때 지정합니다.").optional(),
      season: z
        .string()
        .min(1)
        .optional()
        .describe(`변경할 시즌: ${SEASONS}. 등수가 있는 프로젝트는 활동 점수 권한이 필요합니다.`),
      title: z.string().min(1).optional().describe("새 제목."),
      ...projectFields,
      members: replacement(
        "새 참여자(회원) 목록. guests와 함께 기존 참여자 전체를 대체합니다. 유지되는 참여자의 팀장 지정은 변경하지 않습니다. 빈 목록 []은 모두 제거합니다.",
      ).optional(),
      guests: list(
        "새 참여자 중 명단에 없는 사람의 이름 목록. members와 함께 기존 참여자 전체를 대체합니다.",
      ).optional(),
      add_members: list("추가할 참여자(회원) 목록. 이미 등록된 참여자는 제외합니다.").optional(),
      add_guests: list("추가할 참여자 중 명단에 없는 사람의 이름 목록.").optional(),
      remove_members: list(
        "제거할 참여자의 이름 또는 id 목록. 명단에 없는 참여자도 지정할 수 있습니다.",
      ).optional(),
      tags: replacement(
        "새 태그 목록. 기존 태그 전체를 대체합니다. 빈 목록 []은 모두 제거합니다.",
      ).optional(),
      add_tags: list("추가할 태그 목록. 존재하지 않는 이름은 새 태그로 생성합니다.").optional(),
      remove_tags: list("제거할 태그 목록.").optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("projects_update"),
    examples: [
      'aiku projects update --project <project-id> --add-members "김철수" --remove-members "홍길동"',
      "aiku projects update --projects <project-id>,<project-id> --add-tags llm",
    ],
    requests: [
      "그 프로젝트에 김철수 추가하고 홍길동 빼줘",
      "25-2 프로젝트 세 개에 LLM 태그 달아줘",
      "이 프로젝트 1등으로 해줘",
    ],
  }),
  defineOp({
    name: "projects.remove",
    summary:
      "프로젝트를 참여자, 태그 연결과 함께 삭제합니다. 발표자료 또는 사진이 있으면 force가, 등수가 있으면 활동 점수 권한(회장단)이 필요합니다.",
    capability: "projects:write",
    risk: "low",
    destructive: true,
    input: z.object({
      project: z.uuid().optional().describe("삭제할 프로젝트 id."),
      projects: ids("삭제할 프로젝트 id 목록. projects_list로 조회합니다.").optional(),
      force,
      dry_run: dryRun,
    }),
    rpc: rpc("projects_remove"),
    examples: ["aiku projects remove --project <project-id> --dry-run"],
    requests: ["중복으로 들어간 프로젝트 지워줘"],
  }),
  defineOp({
    name: "tags.list",
    summary: "분야 태그의 이름, 약어, 사용 건수(프로젝트, AIKUTHON, 트랙, 발표)를 조회합니다.",
    capability: "tags:read",
    risk: "read",
    input: z.object({
      query: z.string().min(1).optional().describe("이름의 일부 또는 약어."),
      unused: z.boolean().optional().describe("사용되지 않는 태그만 조회합니다."),
    }),
    rpc: rpc("tags_list"),
    examples: ["aiku tags list", "aiku tags list --unused"],
    requests: ["태그 목록 보여줘", "LLM 비슷한 태그 있어?"],
  }),
  defineOp({
    name: "tags.rename",
    summary:
      "태그의 이름 또는 약어를 변경합니다. 다른 태그가 사용 중인 이름은 거부하며, 태그를 통합하려면 tags_merge를 사용합니다.",
    capability: "tags:write",
    risk: "low",
    input: z.object({
      tag: z.string().min(1).describe("변경할 태그의 이름, 약어 또는 id."),
      name: z.string().min(1).optional().describe("새 이름."),
      abbreviation: z.string().optional().describe('새 약어. 예: "RL". ""을 지정하면 삭제합니다.'),
      dry_run: dryRun,
    }),
    rpc: rpc("tags_rename"),
    examples: ['aiku tags rename --tag rl --name "Reinforcement Learning"'],
    requests: [
      "Reinforcement learning 태그 이름을 Reinforcement Learning으로",
      "RL을 줄임말로 달아줘",
    ],
  }),
  defineOp({
    name: "tags.merge",
    summary:
      "복수 태그를 하나로 통합합니다. 프로젝트, AIKUTHON, 트랙, 발표의 연결을 into로 이전하고 기존 태그는 삭제합니다. into가 존재하지 않으면 생성합니다.",
    capability: "tags:write",
    risk: "low",
    destructive: true,
    input: z.object({
      tags: list("통합 후 삭제할 태그의 이름, 약어 또는 id 목록."),
      into: z
        .string()
        .min(1)
        .describe("유지할 태그의 이름 또는 약어. 존재하지 않는 이름은 새 태그로 생성합니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("tags_merge"),
    examples: ['aiku tags merge --tags "자연어처리" --into nlp'],
    requests: ["nlp, 자연어처리 태그를 NLP로 합쳐줘"],
  }),
  defineOp({
    name: "tags.remove",
    summary:
      "태그를 삭제합니다. 프로젝트 또는 AIKUTHON에서 사용 중인 태그는 force를 지정해야 연결과 함께 삭제합니다. 발표 트랙으로 사용 중인 태그는 삭제할 수 없으며 tags_merge로 통합합니다.",
    capability: "tags:write",
    risk: "low",
    destructive: true,
    input: z.object({
      tags: list("삭제할 태그의 이름, 약어 또는 id 목록."),
      force,
      dry_run: dryRun,
    }),
    rpc: rpc("tags_remove"),
    examples: ['aiku tags remove --tags "테스트" --dry-run'],
    requests: ["안 쓰는 태그 지워줘", "테스트 태그 연결까지 다 지워줘"],
  }),
] as const;
