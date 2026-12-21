import { z } from "zod";
import { defineOp } from "../define-op";
import { rpc } from "../fields";

/** Projects and who took part in them. */
export const projectsOps = [
  defineOp({
    name: "projects.list",
    summary: "프로젝트를 시즌, 제목 일부, 수상 여부로 찾습니다.",
    capability: "projects:read",
    risk: "read",
    input: z.object({
      season: z.string().min(1).optional().describe("시즌. 빼면 모든 시즌."),
      query: z.string().min(1).optional().describe("제목의 일부."),
      awarded: z.boolean().optional().describe("수상한 프로젝트만."),
    }),
    rpc: rpc("projects_list"),
    examples: ["25-2 우수 프로젝트", "LLM 들어간 프로젝트"],
  }),
  defineOp({
    name: "projects.get",
    summary: "프로젝트 하나의 소개, 참여자, 태그, 링크와 발표자료·사진의 키를 봅니다.",
    capability: "projects:read",
    risk: "read",
    input: z.object({ project: z.uuid().describe("프로젝트 id. projects_list에서 얻습니다.") }),
    rpc: rpc("projects_get"),
  }),
] as const;
