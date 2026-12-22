import { z } from "zod";
import { defineOp } from "../define-op";
import { dryRun, rpc } from "../fields";

/**
 * The change history: every command and every save on the admin canvas is one
 * batch of logged rows, which can be taken back as a whole until the history is cleared.
 */
export const historyOps = [
  defineOp({
    name: "history.list",
    summary:
      "최근에 저장하거나 되돌린 변경(관리 화면의 저장과 명령)을 요약해 봅니다. 한 번에 한 쪽씩, 전체 건수(total)와 쪽 번호(page), 쪽 수(pages)를 함께 알려 줍니다.",
    capability: "history:read",
    risk: "read",
    input: z.object({
      limit: z.number().int().min(1).max(100).optional().describe("한 쪽에 몇 건까지. 기본 20."),
      page: z.number().int().min(1).optional().describe("몇 번째 쪽. 1이 가장 최근. 기본 1."),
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
  defineOp({
    name: "history.clear",
    summary:
      "변경 기록을 전부 영구히 지웁니다. 지금까지 바뀐 내용은 모두 바뀐 상태 그대로 남고, 그 변경들은 다시는 되돌릴 수 없습니다. 기록을 지운 것도 되돌릴 수 없습니다. 먼저 dry_run으로 몇 건(count)이 지워지는지 보여 주고, 사용자가 분명히 동의했을 때만 실행하세요.",
    capability: "history:write",
    risk: "high",
    input: z.object({ dry_run: dryRun }),
    rpc: rpc("history_clear"),
    examples: ["변경 기록 전부 비워줘", "지금까지 변경은 확정하고 기록은 싹 지워줘"],
  }),
] as const;
