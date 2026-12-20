# aiku-cli

AIKU 운영진과 운영진의 AI 에이전트(Claude, Codex)가 AIKU DB에 닿는 연산을 한 곳에 정의하는 저장소입니다.

- `packages/core` (`@aiku/core`): 연산 카탈로그. 연산 하나의 이름, 입력 스키마(zod), 설명, 필요한 권한, 위험도, DB 함수를 `defineOp`로 정의합니다. CLI 명령과 MCP 도구(`aiku-mcp`)는 모두 이 카탈로그에서 만들어집니다.
- `packages/cli` (`@aiku/cli`): `aiku` 명령.

연산이 실제로 실행되는 곳은 [aiku-page](https://github.com/AIKU-Official/aiku-page)의 `supabase/migrations`에 있는 `ops` 스키마 함수입니다. 스키마는 aiku-page에서만 바꿉니다.

## 개발

이 저장소는 aiku-page의 `tools/aiku-cli`에 submodule로 들어 있습니다. 보통은 aiku-page에서 함께 작업합니다.

```sh
pnpm install
pnpm typecheck && pnpm test
pnpm build && node packages/cli/dist/aiku.mjs --version
```

submodule 안에서 바꾼 것은 이 저장소에 먼저 커밋하고 푸시한 뒤, aiku-page에서 포인터를 커밋합니다.
