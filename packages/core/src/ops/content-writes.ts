import { z } from "zod";
import { defineOp } from "../define-op";
import { dryRun, guests, kind, list, number, rpc, season, uploadItem } from "../fields";

/**
 * Writing the site's content: the talks of a program session, projects and
 * their participants, and the field tags both use. People are roster members
 * ("이찬", "이찬(7)", or an id); anyone not on the roster is given apart, as a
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
    .describe("회차 id. sessions_list에서 얻습니다. 주면 season·kind·number는 쓰지 않습니다."),
  season,
  kind: kind.describe(
    "프로그램 이름이나 코드: 세미나, 주니어 모멘텀, 시니어 모멘텀, DeepIntoDeep.",
  ),
  number,
};

const talkTitle = z.string().max(200).describe("발표 제목. 200자까지.");
const keywords = z
  .union([z.array(z.string().min(1).max(40)).max(8), z.string()])
  .describe(
    '키워드 목록이나 "a, b"처럼 쉼표로 나눈 글. 8개, 하나에 40자까지. 같은 키워드는 한 번만 남습니다.',
  );
const track = z
  .string()
  .describe(
    "트랙 이름이나 줄임말(예: NLP, RL). 트랙이 있는 회차(시니어 모멘텀 26-여름부터)에는 꼭 주고, 없는 회차에는 주지 않습니다.",
  );
const speakers = list(
  '발표자: 회원 이름이나 id 목록. 같은 이름이 여럿이면 "이찬(7)"처럼 기수를 붙입니다. 명단에 없는 이름은 거절되니 guests에 넣으세요.',
);
const force = z
  .boolean()
  .optional()
  .describe(
    "딸린 것(발표자료·사진 파일, 리뷰, 태그 연결)까지 함께 지울 때 true. 파일은 다음 밤 저장소 정리 때 지워져, 그 뒤에는 되돌려도 돌아오지 않습니다.",
  );

/** How an agent sends files, said once for every operation that takes them. */
const UPLOAD_STEPS =
  "파일은 세 단계로 올립니다: (1) dry_run true로 파일마다 name과 bytes만 주면 답의 uploads에 파일마다 url, content_type, path가 옵니다. (2) 각 파일을 그 url로 PUT합니다(헤더 content-type, content-length). (3) 같은 인자에 path를 채우고 dry_run false로 다시 실행해야 저장됩니다.";

const projectFields = {
  one_line: z.string().max(300).optional().describe("한 줄 소개."),
  markdown: z.string().optional().describe("본문 소개(Markdown)."),
  github_url: z
    .string()
    .regex(/^(https?:\/\/\S+)?$/)
    .optional()
    .describe('GitHub 등 링크, https://로 시작. 빈 글("")이면 링크를 지웁니다.'),
  award_rank: z
    .number()
    .int()
    .min(1)
    .max(3)
    .nullable()
    .optional()
    .describe(
      "우수 프로젝트 등수 1, 2, 3. null이면 등수를 지웁니다. 등수는 참여자의 활동 점수가 되어 활동 점수 권한(회장단)이 필요합니다.",
    ),
  leaders: list(
    "리더: 참여자 중 이끄는 사람의 이름 목록. 주면 정확히 이 사람들만 리더가 됩니다.",
  ).optional(),
};

/** Talks of program sessions, projects and field tags, written by officers. */
export const contentWriteOps = [
  defineOp({
    name: "talks.list",
    summary:
      "회차의 발표 목록을 id와 함께 봅니다(제목, 키워드, 트랙, 발표자, 발표자료의 id·이름·크기). number를 빼면 그 시즌 그 프로그램의 모든 회차를 봅니다.",
    capability: "sessions:read",
    risk: "read",
    input: z.object(sessionRef),
    rpc: rpc("talks_list"),
    examples: ["26-2 세미나 12회 발표 목록", "이번 시즌 시니어 모멘텀 발표 전부"],
  }),
  defineOp({
    name: "talks.add",
    summary:
      "회차에 발표를 더합니다. 발표자(speakers), 제목, 키워드, 트랙을 줍니다. each를 켜면 발표자 한 명마다 빈 발표를 하나씩 만들어, 발표자가 사이트에서 채우게 합니다.",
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
          "true면 발표자 한 명마다 발표를 하나씩 만듭니다. 이때는 title과 keywords를 주지 않습니다.",
        ),
      title: talkTitle.optional(),
      keywords: keywords.optional(),
      track: track.optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("talks_add"),
    examples: [
      "26-2 세미나 12회에 이찬 발표 추가, 제목은 Diffusion 입문",
      "세미나 13회 발표자 이찬, 김용주, 박서연 한 명씩 추가",
      "26-여름 시니어 모멘텀 3회 NLP 트랙에 이찬 발표 추가",
    ],
  }),
  defineOp({
    name: "talks.update",
    summary:
      "발표를 고칩니다. 여러 발표(talks)는 키워드와 트랙만 한꺼번에, 제목과 발표자는 발표 하나(talk)씩 바꿉니다. speakers·guests를 주면 발표자를 통째로 바꿉니다.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      talk: z.uuid().optional().describe("발표 id. talks_list에서 얻습니다."),
      talks: ids("발표 id 목록. 키워드나 트랙을 여러 발표에 한꺼번에 줄 때.").optional(),
      title: talkTitle.optional(),
      keywords: keywords.optional().describe("새 키워드 목록. 빈 목록이면 키워드를 지웁니다."),
      track: track.optional(),
      speakers: speakers
        .optional()
        .describe("새 발표자(회원) 목록. guests와 함께 지금 발표자를 통째로 바꿉니다."),
      guests: guests.optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("talks_update"),
    examples: ["그 발표 제목을 Diffusion 입문으로 바꿔줘", "이 발표 두 개 RL 트랙으로 옮겨줘"],
  }),
  defineOp({
    name: "talks.remove",
    summary:
      "발표를 지웁니다. 발표자료나 리뷰가 딸린 발표는 force가 있어야 지우고, 리뷰가 딸리면 리뷰를 다룰 권한(회장단)도 필요합니다.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      talk: z.uuid().optional().describe("지울 발표 id."),
      talks: ids("지울 발표 id 목록. talks_list에서 얻습니다.").optional(),
      force,
      dry_run: dryRun,
    }),
    rpc: rpc("talks_remove"),
    examples: ["세미나 12회에 잘못 넣은 발표 지워줘"],
  }),
  defineOp({
    name: "talks.files_add",
    summary: `발표에 발표자료(PDF)를 더합니다. 한 발표에 5개까지. ${UPLOAD_STEPS}`,
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      talk: z.uuid().describe("발표 id. talks_list에서 얻습니다."),
      files: z
        .array(uploadItem("올릴 PDF 하나."))
        .min(1)
        .describe("올릴 PDF 목록: 파일마다 name, bytes (실제로 저장할 때는 path도)."),
      dry_run: dryRun,
    }),
    rpc: rpc("talks_files_add"),
    uploads: [{ arg: "files", many: true, kind: "pdf" }],
    examples: ["세미나 12회 이찬 발표에 slides.pdf 올려줘"],
  }),
  defineOp({
    name: "talks.files_remove",
    summary:
      "발표에서 발표자료를 뺍니다. 파일은 talks_list의 files에 나오는 id나 이름으로 고릅니다. 파일은 다음 밤 저장소 정리 때 지워지므로, 하루 안에는 history_undo로 되돌릴 수 있습니다.",
    capability: "sessions:write",
    risk: "low",
    input: z.object({
      talk: z.uuid().describe("발표 id. talks_list에서 얻습니다."),
      files: list("뺄 파일의 id나 이름 목록. 같은 이름의 파일이 둘이면 id로 고릅니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("talks_files_remove"),
    examples: ["그 발표에서 잘못 올린 draft.pdf 빼줘"],
  }),
  defineOp({
    name: "projects.files_set",
    summary: `프로젝트의 발표자료(PDF)와 사진을 바꿉니다. presentation은 발표자료를 바꾸고(null이면 지움), images_add는 사진을 더하고, images_remove는 projects_get의 image_paths에 있는 사진을 뺍니다. ${UPLOAD_STEPS}`,
    capability: "projects:write",
    risk: "low",
    input: z.object({
      project: z.uuid().describe("프로젝트 id. projects_list에서 얻습니다."),
      presentation: uploadItem(
        "새 발표자료 PDF: name, bytes (실제로 저장할 때는 path도). 지금 발표자료를 바꿉니다.",
      )
        .nullable()
        .optional()
        .describe(
          "새 발표자료 PDF: name, bytes (실제로 저장할 때는 path도). null이면 발표자료를 지웁니다.",
        ),
      images_add: z
        .array(uploadItem("더할 사진 하나."))
        .optional()
        .describe(
          "더할 사진 목록(gif, jpeg, jpg, png, webp): 파일마다 name, bytes (실제로 저장할 때는 path도).",
        ),
      images_remove: list("뺄 사진의 키 목록. projects_get의 image_paths에서 고릅니다.").optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("projects_files_set"),
    uploads: [
      { arg: "presentation", many: false, kind: "pdf" },
      { arg: "images_add", many: true, kind: "image" },
    ],
    examples: ["그 프로젝트 발표자료를 final.pdf로 바꿔줘", "프로젝트에 사진 두 장 추가해줘"],
  }),
  defineOp({
    name: "projects.add",
    summary:
      "프로젝트를 더합니다: 시즌, 제목, 소개, 링크, 참여자(members, guests)와 리더, 태그, 등수. 발표자료와 사진은 만든 뒤 projects_files_set으로 올립니다.",
    capability: "projects:write",
    risk: "low",
    input: z.object({
      season: z.string().min(1).describe("프로젝트의 시즌: 26-1, 26-여름, 26-2, 26-겨울."),
      title: z.string().min(1).describe("프로젝트 제목."),
      ...projectFields,
      members: list(
        '참여자: 회원 이름이나 id 목록. 같은 이름이 여럿이면 "이찬(7)"처럼. 명단에 없는 이름은 거절되니 guests에 넣으세요.',
      ).optional(),
      guests: guests.optional(),
      tags: list(
        "분야 태그 목록. 있는 태그는 대소문자나 줄임말로도 찾고, 없는 이름은 새 태그가 됩니다.",
      ).optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("projects_add"),
    examples: [
      "26-1 프로젝트 추가: 제목 X, 참여자 이찬(리더), 김용주, 태그 NLP, LLM",
      "YBIGTA 참가자 홍길동도 넣어서 프로젝트 등록해줘",
    ],
  }),
  defineOp({
    name: "projects.update",
    summary:
      "프로젝트를 고칩니다. 여러 프로젝트(projects)는 시즌과 태그만 한꺼번에, 나머지는 하나(project)씩. members·guests는 참여자를, tags는 태그를 통째로 바꾸고, add_·remove_는 더하고 뺍니다.",
    capability: "projects:write",
    risk: "low",
    input: z.object({
      project: z.uuid().optional().describe("프로젝트 id. projects_list에서 얻습니다."),
      projects: ids(
        "프로젝트 id 목록. 시즌이나 태그를 여러 프로젝트에 한꺼번에 바꿀 때.",
      ).optional(),
      season: z
        .string()
        .min(1)
        .optional()
        .describe("옮길 시즌. 등수가 있는 프로젝트를 옮기려면 활동 점수 권한이 필요합니다."),
      title: z.string().min(1).optional().describe("새 제목."),
      ...projectFields,
      members: list(
        "새 참여자(회원) 목록. guests와 함께 지금 참여자를 통째로 바꿉니다. 남는 리더는 리더로 남습니다.",
      ).optional(),
      guests: list(
        "새 참여자 중 명단에 없는 사람의 이름 목록. members와 함께 통째로 바꿀 때.",
      ).optional(),
      add_members: list("더할 참여자(회원) 목록. 이미 있는 사람은 건너뜁니다.").optional(),
      add_guests: list("더할 참여자 중 명단에 없는 사람의 이름 목록.").optional(),
      remove_members: list("뺄 참여자의 이름(회원이든 아니든)이나 id 목록.").optional(),
      tags: list("새 태그 목록. 지금 태그를 통째로 바꿉니다.").optional(),
      add_tags: list("더할 태그 목록. 없는 이름은 새 태그가 됩니다.").optional(),
      remove_tags: list("뺄 태그 목록.").optional(),
      dry_run: dryRun,
    }),
    rpc: rpc("projects_update"),
    examples: [
      "그 프로젝트에 김용주 추가하고 홍길동 빼줘",
      "25-2 프로젝트 세 개에 LLM 태그 달아줘",
      "이 프로젝트 1등으로 해줘",
    ],
  }),
  defineOp({
    name: "projects.remove",
    summary:
      "프로젝트를 참여자, 태그 연결과 함께 지웁니다. 발표자료나 사진이 있으면 force가, 등수가 있으면 활동 점수 권한(회장단)이 필요합니다.",
    capability: "projects:write",
    risk: "low",
    input: z.object({
      project: z.uuid().optional().describe("지울 프로젝트 id."),
      projects: ids("지울 프로젝트 id 목록. projects_list에서 얻습니다.").optional(),
      force,
      dry_run: dryRun,
    }),
    rpc: rpc("projects_remove"),
    examples: ["중복으로 들어간 프로젝트 지워줘"],
  }),
  defineOp({
    name: "tags.list",
    summary: "분야 태그를 줄임말, 쓰인 곳 수(프로젝트, AIKUTHON, 트랙, 발표)와 함께 봅니다.",
    capability: "tags:read",
    risk: "read",
    input: z.object({
      query: z.string().min(1).optional().describe("이름의 일부나 줄임말."),
      unused: z.boolean().optional().describe("true면 아무 데도 안 쓰인 태그만."),
    }),
    rpc: rpc("tags_list"),
    examples: ["태그 목록 보여줘", "LLM 비슷한 태그 있어?"],
  }),
  defineOp({
    name: "tags.rename",
    summary:
      "태그의 이름이나 줄임말을 바꿉니다. 다른 태그가 이미 쓰는 이름이면 거절하니, 둘을 하나로 만들려면 tags_merge를 씁니다.",
    capability: "tags:write",
    risk: "low",
    input: z.object({
      tag: z.string().min(1).describe("바꿀 태그의 이름, 줄임말, 또는 id."),
      name: z.string().min(1).optional().describe("새 이름."),
      abbreviation: z
        .string()
        .optional()
        .describe('새 줄임말(예: RL). 빈 글("")이면 줄임말을 지웁니다.'),
      dry_run: dryRun,
    }),
    rpc: rpc("tags_rename"),
    examples: [
      "Reinforcement learning 태그 이름을 Reinforcement Learning으로",
      "RL을 줄임말로 달아줘",
    ],
  }),
  defineOp({
    name: "tags.merge",
    summary:
      "여러 태그를 하나로 합칩니다. 프로젝트, AIKUTHON, 트랙과 발표의 연결을 모두 into로 옮기고 합친 태그는 지웁니다. into가 없는 이름이면 새로 만듭니다.",
    capability: "tags:write",
    risk: "low",
    input: z.object({
      tags: list("합쳐서 없앨 태그의 이름, 줄임말, 또는 id 목록."),
      into: z
        .string()
        .min(1)
        .describe("남길 태그의 이름이나 줄임말. 없는 이름이면 그 이름으로 새로 만듭니다."),
      dry_run: dryRun,
    }),
    rpc: rpc("tags_merge"),
    examples: ["nlp, 자연어처리 태그를 NLP로 합쳐줘"],
  }),
  defineOp({
    name: "tags.remove",
    summary:
      "태그를 지웁니다. 프로젝트나 AIKUTHON이 쓰는 태그는 force가 있어야 연결째 지우고, 발표 트랙으로 쓰이는 태그는 지우지 않습니다(tags_merge로 합칩니다).",
    capability: "tags:write",
    risk: "low",
    input: z.object({
      tags: list("지울 태그의 이름, 줄임말, 또는 id 목록."),
      force,
      dry_run: dryRun,
    }),
    rpc: rpc("tags_remove"),
    examples: ["안 쓰는 태그 지워줘", "테스트 태그 연결까지 다 지워줘"],
  }),
] as const;
