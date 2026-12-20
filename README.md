# aiku-cli

AIKU 운영진과 운영진의 AI 에이전트(Claude, Codex)가 AIKU DB에 닿는 연산을 한 곳에 정의하는 저장소입니다.

- `packages/core` (`@aiku/core`): 연산 카탈로그. 연산 하나의 이름, 입력 스키마(zod), 설명, 필요한 권한, 위험도, DB 함수를 `defineOp`로 정의합니다. CLI 명령과 MCP 도구(`aiku-mcp`)는 모두 이 카탈로그에서 만들어집니다.
- `packages/cli` (`@aiku/cli`): `aiku` 명령.

연산이 실제로 실행되는 곳은 [aiku-page](https://github.com/AIKU-Official/aiku-page)의 `supabase/migrations`에 있는 `ops` 스키마 함수입니다. 스키마는 aiku-page에서만 바꿉니다.

## 연산

지금 카탈로그에는 읽기 연산 12개가 있습니다: `seasons.resolve`, `members.find`, `members.get`, `members.roster`,
`sessions.list`, `attendance.get`, `points.summary`, `points.at_risk`, `projects.list`, `projects.get`,
`recruitment.current`, `history.list`. 연산마다 DB에 같은 이름의 함수(`ops.members_find` 등)가 있고,
그 함수가 실행하는 사람(actor, 회원 id)의 권한을 다시 확인합니다. 권한은 네 단계입니다(높은 순).

- 루트: 모든 것. 직책과 상관없이 유지됩니다.
- 회장단(최신 기수 회장·부회장): 루트 지정을 빼고 모든 것.
- 기술학술부장(최신 기수): 회원 정보를 뺀 모든 것. 개인 기록(상벌점, 출석, 리뷰, 프로필, 계정 연결, 학번, 변경 기록)은 읽지도 고치지도 못하고, 명단·직책·기수는 읽기만 합니다.
- 일반 학회원: 자기 것(`me`)과 공개 사이트에 나오는 것(시즌, 세션, 프로젝트, 아이쿠톤, 모집, 태그, 캘린더)만 읽습니다.

규칙은 aiku-page의 `supabase/migrations/20261221000030_access_levels.sql`(`ops.actor_can`) 한 곳에 있습니다.

회원은 이름이나 id로 가리킵니다. 같은 이름이 여럿이면 DB가 후보를 알려 주며 거절하므로(`OPS_AMBIGUOUS`),
기수(`generation`)나 id로 다시 물으면 됩니다. 거절과 오류는 `OPS_FORBIDDEN`, `OPS_NOT_FOUND`, `OPS_AMBIGUOUS`,
`OPS_INVALID_ARGS`, `OPS_UNAVAILABLE` 코드와 한국어 설명으로 옵니다.

## aiku 명령

```sh
aiku --local --as <회원 id> points at-risk --season 26-2 --kind 세미나
aiku --local members get --member 홍길동 --generation 8 --json
aiku points at-risk --help
```

- `--local`: 로컬 Supabase 스택에 `aiku_agent`로 연결합니다. 연결 URL은 환경변수 `AIKU_AGENT_DB_URL`이나,
  aiku-page에서 `pnpm db:agent:local`이 만드는 `.env.agent.local`에서 읽습니다. 운영 DB에는 아직 연결하지 않습니다.
- `--as`: 누구의 권한으로 실행할지(회원 id). 없으면 `AIKU_ACTOR`.
- `--json`: 답을 JSON 한 줄로.

## 개발

이 저장소는 aiku-page의 `tools/aiku-cli`에 submodule로 들어 있습니다. 보통은 aiku-page에서 함께 작업합니다.

```sh
pnpm install
pnpm typecheck && pnpm test
pnpm build && node packages/cli/dist/aiku.mjs --version
```

`packages/core/src/ops.types.ts`는 DB에서 만든 파일입니다. aiku-page에서 `pnpm db:types:ops`로 다시 만듭니다.
카탈로그의 `rpc`가 이 파일에 없는 함수를 가리키면 타입 검사가 실패합니다.

submodule 안에서 바꾼 것은 이 저장소에 먼저 커밋하고 푸시한 뒤, aiku-page에서 포인터를 커밋합니다.
