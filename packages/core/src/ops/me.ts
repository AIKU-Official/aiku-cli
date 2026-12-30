import { z } from "zod";
import { defineOp } from "../define-op";
import { dryRun, rpc } from "../fields";

/**
 * The member's own things: what they have to do, and the address their calendar app
 * subscribes to. The member is whoever is signed in, so none of these takes a name.
 */
export const meOps = [
  defineOp({
    name: "todo.list",
    summary:
      "본인의 TODO를 조회합니다. 발표자료를 등록하지 않은 예정된 발표(slides)와 7일 이내의 출석 대상 일정(session)을 반환합니다.",
    capability: "me:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("todo_list"),
    examples: ["aiku todo list"],
    requests: ["내가 지금 해야 할 거 뭐 있어?", "나 발표자료 안 올린 발표 있어?"],
  }),
  defineOp({
    name: "calendar.link",
    summary:
      "본인의 캘린더 구독 주소(url)를 조회합니다. Google 캘린더, Apple 캘린더 등에 URL로 추가하면 AIKU 일정과 본인의 발표일이 표시되고 이후 변경 사항도 반영됩니다. 주소를 아는 사람은 누구나 해당 캘린더를 볼 수 있으므로 다른 사람에게 공유하지 않아야 합니다. Dashboard를 이용할 수 있는 주니어, 시니어, 활동 OB에게만 제공합니다.",
    capability: "me:read",
    risk: "read",
    input: z.object({}),
    rpc: rpc("calendar_link"),
    examples: ["aiku calendar link"],
    requests: ["AIKU 일정 내 구글 캘린더에 넣고 싶어", "내 캘린더 구독 주소 알려줘"],
  }),
  defineOp({
    name: "calendar.renew",
    summary:
      "본인의 캘린더 구독 주소를 새로 발급하고 기존 주소를 폐기합니다. 주소가 유출된 경우에 사용합니다. 기존 주소로 구독한 캘린더는 갱신이 중단되므로 새 주소로 다시 구독해야 합니다. 변경 기록에 남지 않으며 되돌릴 수 없습니다. 사용자가 이 사실을 알고 동의했을 때만 실행합니다.",
    capability: "me:write",
    risk: "high",
    input: z.object({ dry_run: dryRun }),
    rpc: rpc("calendar_renew"),
    examples: ["aiku calendar renew --dry-run", "aiku calendar renew"],
    requests: ["캘린더 주소가 남한테 넘어갔어, 바꿔줘"],
  }),
] as const;
