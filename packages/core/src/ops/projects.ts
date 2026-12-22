import { z } from "zod";
import { defineOp } from "../define-op";
import { rpc, SEASONS } from "../fields";

/** Projects and who took part in them. */
export const projectsOps = [
  defineOp({
    name: "projects.list",
    summary: "프로젝트를 시즌, 제목 일부, 수상 여부로 검색합니다.",
    capability: "projects:read",
    risk: "read",
    input: z.object({
      season: z.string().min(1).optional().describe(`시즌: ${SEASONS}. 생략 시 모든 시즌.`),
      query: z.string().min(1).optional().describe("제목의 일부."),
      awarded: z.boolean().optional().describe("수상한 프로젝트만 조회합니다."),
    }),
    rpc: rpc("projects_list"),
    examples: ["aiku projects list --season 25-2 --awarded", 'aiku projects list --query "llm"'],
    requests: ["25-2 우수 프로젝트", "LLM 들어간 프로젝트"],
  }),
  defineOp({
    name: "projects.get",
    summary: "프로젝트 하나의 소개, 참여자, 태그, 링크, 발표자료와 사진의 키를 조회합니다.",
    capability: "projects:read",
    risk: "read",
    input: z.object({ project: z.uuid().describe("프로젝트 id. projects_list로 조회합니다.") }),
    rpc: rpc("projects_get"),
    examples: ["aiku projects get --project <project-id>"],
  }),
] as const;
