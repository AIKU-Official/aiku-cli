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
      "최근 변경 기록(관리 화면의 저장과 명령)을 페이지 단위로 조회합니다. 전체 건수(total), 현재 페이지(page), 전체 페이지 수(pages)를 함께 반환합니다.",
    capability: "history:read",
    risk: "read",
    input: z.object({
      limit: z.number().int().min(1).max(100).optional().describe("페이지당 최대 건수. 기본값 20."),
      page: z.number().int().min(1).optional().describe("페이지 번호. 1이 최신. 기본값 1."),
    }),
    rpc: rpc("history_list"),
    examples: ["aiku history list", "aiku history list --limit 10 --page 2"],
    requests: ["최근에 누가 뭘 고쳤어?"],
  }),
  defineOp({
    name: "history.undo",
    summary:
      "저장된 변경 하나(명령의 batch 또는 관리 화면의 저장)를 전체 단위로 되돌립니다. 이후 같은 행을 변경한 기록이 있으면 거부합니다.",
    capability: "history:write",
    risk: "low",
    destructive: true,
    input: z.object({
      batch: z.uuid().describe("되돌릴 변경의 id. 명령 결과의 batch 또는 history_list의 id."),
      dry_run: dryRun,
    }),
    rpc: rpc("history_undo"),
    examples: ["aiku history undo --batch <batch-id>"],
    requests: ["방금 준 감점 되돌려", "마지막 변경 취소해줘"],
  }),
  defineOp({
    name: "history.clear",
    summary:
      "변경 기록 전체를 영구히 삭제합니다. 현재 데이터는 그대로 유지되며, 삭제된 기록의 변경과 이 삭제 자체는 되돌릴 수 없습니다. 루트 권한이 필요합니다. 먼저 dry_run으로 삭제할 건수(count)를 제시하고, 사용자가 명시적으로 동의했을 때만 실행해야 합니다.",
    capability: "roots:write",
    risk: "high",
    input: z.object({ dry_run: dryRun }),
    rpc: rpc("history_clear"),
    examples: ["aiku history clear --dry-run", "aiku history clear"],
    requests: ["변경 기록 전부 비워줘", "지금까지 변경은 확정하고 기록은 싹 지워줘"],
  }),
] as const;
