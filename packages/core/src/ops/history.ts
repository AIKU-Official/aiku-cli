import { z } from "zod";
import { defineOp } from "../define-op";
import { dryRun, rpc } from "../fields";

/**
 * The change history: every command and every save on the admin canvas is one
 * batch of logged rows, which can be taken back as a whole.
 */
export const historyOps = [
  defineOp({
    name: "history.list",
    summary: "최근에 저장하거나 되돌린 변경(관리 화면의 저장과 명령)을 요약해 봅니다.",
    capability: "history:read",
    risk: "read",
    input: z.object({
      limit: z.number().int().min(1).max(100).optional().describe("몇 건까지. 기본 20."),
    }),
    rpc: rpc("history_list"),
    examples: ["최근에 누가 뭘 고쳤어?"],
  }),
  defineOp({
    name: "history.undo",
    summary:
      "저장된 변경 하나(명령의 batch, 또는 관리 화면의 저장)를 통째로 되돌립니다. 그 뒤에 같은 행을 바꾼 변경이 있으면 거절합니다.",
    capability: "history:write",
    risk: "low",
    input: z.object({
      batch: z.uuid().describe("되돌릴 변경의 id. 명령 결과의 batch나 history_list의 id."),
      dry_run: dryRun,
    }),
    rpc: rpc("history_undo"),
    examples: ["방금 준 감점 되돌려", "마지막 변경 취소해줘"],
  }),
] as const;
