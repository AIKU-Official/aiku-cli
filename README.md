<div align="center">

<img src="docs/banner.svg" alt="AIKU Command Line Interface" width="100%" />

# aiku-cli

고려대학교 딥러닝 학회 **AIKU**의 운영을 터미널에서 하는 `aiku` 명령입니다.<br />
명단, 일정, 출석, 활동 점수, 발표, 프로젝트를 한 줄로 찾고 고칩니다.

**[aiku.kr](https://aiku.kr)** · [aiku-page](https://github.com/AIKU-Official/aiku-page) · [aiku-mcp](https://github.com/AIKU-Official/aiku-mcp)

[![Release](https://img.shields.io/github/v/release/AIKU-Official/aiku-cli?label=release&color=21d081)](https://github.com/AIKU-Official/aiku-cli/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/AIKU-Official/aiku-cli/ci.yml?branch=main&label=CI)](https://github.com/AIKU-Official/aiku-cli/actions/workflows/ci.yml)
![Homebrew](https://img.shields.io/badge/Homebrew-tap-FBB040?logo=homebrew&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-ratatui-000000?logo=rust&logoColor=white)
![Platforms](https://img.shields.io/badge/macOS_·_Linux_·_Windows-1d1d1d)

</div>

```sh
brew install aiku-official/aiku/aiku   # 설치
aiku login                             # aiku.kr로 로그인
aiku                                   # 명령 화면 열기
```

## › 무엇을 할 수 있나요

|                                |                                                                                                   |
| ------------------------------ | ------------------------------------------------------------------------------------------------- |
| **명령 화면**                  | `aiku`만 치면 열립니다. 명령을 목록에서 고르거나 입력창에 바로 치고, Tab으로 자동 완성합니다.     |
| **한 줄로 여러 명, 여러 회차** | "7기 전원 활동 점수 -1", "세미나 3~4회 인정결석"처럼 회원과 회차를 묶어서 바꿉니다.               |
| **저장 전 미리보기**           | 쓰기 명령은 누구의 무엇이 바뀌는지 먼저 보여 주고 묻습니다.                                       |
| **통째로 되돌리기**            | 저장한 것은 한 묶음으로 기록되어 `aiku history undo`로 되돌립니다. 변경 기록 비우기만 예외입니다. |
| **내 권한만큼**                | 권한은 DB가 확인합니다. 할 수 없는 명령은 목록에서 빠지거나 흐리게 보입니다.                      |
| **스크립트**                   | `--json`과 종료 코드로 다른 프로그램에서도 씁니다.                                                |

## › 화면

<img src="docs/home.svg" alt="aiku 명령 화면: 왼쪽에 명령 목록, 오른쪽에 설명, 아래에 입력창" width="100%" />

| 자동 완성                                                                         | 결과                                                                 |
| --------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| <img src="docs/complete.svg" alt="points까지 치면 할 수 있는 동작이 뜨는 화면" /> | <img src="docs/result.svg" alt="세미나 일정표를 불러온 결과 화면" /> |

쓰기 명령은 셸에서도 먼저 보여 주고 묻습니다.

<img src="docs/write.svg" alt="활동 점수를 감점하기 전에 대상 세 명과 바뀔 행을 보여 주고 실행할지 묻는 화면" width="100%" />

<sub>화면 속 이름과 값은 예시입니다.</sub>

## › 설치

macOS와 Linux는 Homebrew로 설치합니다. 처음에는 tap까지 함께 적은 이름으로 설치해야 Homebrew가 이 공식을 믿고 받습니다. 그 뒤로는 `aiku`만 써도 됩니다.

```sh
brew install aiku-official/aiku/aiku
brew upgrade aiku                      # 새 버전으로
```

Windows이거나 Homebrew를 쓰지 않으면 [Releases](https://github.com/AIKU-Official/aiku-cli/releases)에서 내 컴퓨터에 맞는 파일을 받아 압축을 풀고, `aiku`(Windows는 `aiku.exe`)를 `PATH`에 있는 폴더에 넣습니다. 파일마다 `.sha256`이 함께 있습니다.

| 컴퓨터               | 파일                                     |
| -------------------- | ---------------------------------------- |
| macOS (Apple 실리콘) | `aiku-<버전>-aarch64-apple-darwin`       |
| macOS (Intel)        | `aiku-<버전>-x86_64-apple-darwin`        |
| Windows              | `aiku-<버전>-x86_64-pc-windows-msvc`     |
| Windows (ARM)        | `aiku-<버전>-aarch64-pc-windows-msvc`    |
| Linux                | `aiku-<버전>-x86_64-unknown-linux-musl`  |
| Linux (ARM)          | `aiku-<버전>-aarch64-unknown-linux-musl` |

macOS에서 처음 열 때 막히면 `xattr -d com.apple.quarantine ./aiku`를 한 번 실행합니다. 소스에서 만들려면 Rust를 깔고 `rust/`에서 `cargo install --path aiku`.

## › 로그인

```sh
aiku login
```

브라우저가 열리고 터미널에 코드(예: `WDJB-MJHT`)가 크게 나옵니다. aiku.kr에 로그인한 브라우저에서 같은 코드인지 확인하고 연결을 누르면 끝납니다. 브라우저가 없는 곳에서는 `aiku login --no-browser`로 주소만 받아 휴대폰에서 열어도 됩니다. 명단에 있고 사이트 계정이 연결된 회원만 연결할 수 있습니다.

- `aiku whoami`: 로그인한 회원과 권한 단계.
- `aiku logout`: 서버에 토큰을 돌려주고 이 컴퓨터에서 지웁니다.

로그인은 설정 폴더의 `aiku/credentials.json`(macOS `~/Library/Application Support`, Linux `~/.config`, Windows `%APPDATA%`)에 저장되고, 이 파일은 나만 읽을 수 있습니다. aiku-mcp의 stdio 모드도 같은 파일을 씁니다. 토큰은 알아서 갱신되고, 갱신이 안 되면 `aiku login`을 다시 하라고 알려 줍니다.

## › 쓰는 법

```sh
aiku                                   # 명령 화면
aiku --help                            # 쓸 수 있는 명령
aiku members find --query 홍
aiku members get --member 홍길동 --generation 8 --json
aiku points at-risk --season 26-2 --kind 세미나
aiku points at-risk --help
aiku points add --generation 7 --points -1 --title "세미나 무단 불참"
aiku points reset --through 26-2          # 26-2까지 모두의 활동 점수를 0점으로
aiku attendance set --season 26-2 --kind 세미나 --numbers 3-4 --members 홍길동,김철수 --status 인정결석 --reason 수업
aiku history undo --batch <id>
```

- `aiku`만 치면 명령 화면이 열립니다. 위에는 로그인한 회원(이름, 기수, 등급, 직책, 권한)이 나옵니다.
- 화면 아래에는 늘 입력창이 있어, 셸에서 `aiku` 뒤에 치는 말을 그대로 칠 수 있습니다(`seasons resolve --season 26-1`; 앞에 `aiku`를 붙여도 됩니다). Tab으로 영역, 동작, 옵션, 고를 수 있는 값을 자동 완성하고, ↑↓로 이전 명령을 다시 부릅니다. 꼭 넣어야 하는 값이 빠지면 양식이 열리고, 쓰기 연산은 셸에서처럼 먼저 묻습니다. `help`, `whoami`, `clear`, `login`, `logout`, `quit`도 칠 수 있습니다.
- Esc(또는 Tab)로 왼쪽 목록에 가서 명령을 고르고(`/`로 찾기), Enter로 인자를 넣는 양식을 열어 실행할 수도 있습니다. 결과는 오른쪽에 나옵니다.
- 명령은 `aiku <영역> [하위] <동작>` 꼴이고, 연산 하나가 명령 하나입니다. 명령 목록은 aiku.kr(`GET /api/ops`)에서 받아 캐시해 두므로, 인터넷이 끊겨도 `--help`는 됩니다. 권한이 없는 명령은 목록에서 빠지고, 명령 화면에서는 흐리게 `권한 없음`으로 보입니다.
- 인자는 옵션으로 줍니다. 꼭 줘야 하는 값은 도움말에 `(필수)`로, 고를 수 있는 값은 그 목록으로 나옵니다. `--input-json '{"member":"홍길동"}'`로 한 번에 줘도 됩니다.
- 쓰기 연산은 보낼 내용을 먼저 보여 주고 실행할지 묻습니다. 묻지 않으려면 `--yes`. 스크립트처럼 터미널이 아닌 곳에서는 `--yes`가 없으면 실행하지 않습니다.
- `--json`: 답을 JSON 한 줄로. 오류는 `{"error":{"code","detail"}}`로 나오고 종료 코드가 0이 아닙니다.
- `AIKU_URL`: 붙을 서버. 기본은 `https://aiku.kr`, 개발 중에는 `AIKU_URL=http://localhost:3000`.
- `aiku completions <bash|zsh|fish|powershell|elvish>`: 셸 자동 완성 스크립트.

### 오류와 종료 코드

오류는 코드와 한국어 설명으로 나옵니다.

| 종료 코드 | 뜻                                                                                       |
| --------- | ---------------------------------------------------------------------------------------- |
| 2         | 명령을 잘못 씀                                                                           |
| 3         | 로그인 필요                                                                              |
| 4         | `OPS_FORBIDDEN`: 권한이 없음                                                             |
| 5         | `OPS_NOT_FOUND`: 찾는 것이 없음                                                          |
| 6         | `OPS_AMBIGUOUS`: 같은 이름이 여럿. 후보를 보고 기수(`generation`)나 id로 다시 가리킵니다 |
| 7         | `OPS_INVALID_ARGS`: 값이 맞지 않음                                                       |
| 8         | 서버나 파일 저장소에 닿지 않음(`OPS_UNAVAILABLE`, `CLI_UPLOAD` 포함)                     |
| 9         | 쓰기를 실행하지 않음                                                                     |

### 일정표

세미나와 모멘텀의 일정표(회차, 날짜, 트랙, 발표자)는 따로 저장하지 않고 세션과 발표에서 바로 만듭니다. 그래서 여기서 바꾸면 사이트의 일정표, 회차 카드, 캘린더가 함께 바뀝니다.

```sh
aiku schedule get --kind 세미나 --season 26-2
aiku schedule set --kind 세미나 --season 27-1 --rows "1회 2027-03-04 | 이찬, 김용주; 2회 2027-03-11 | 박서연"
aiku schedule set --kind "시니어 모멘텀" --season 27-겨울 --tracks CV,NLP --rows "1회 2027-01-14 | CV: 이찬 | NLP: 박서연"
aiku talks move --kind 세미나 --season 27-1 --speaker 이찬 --swap-with 박서연   # 순서 맞바꾸기
aiku talks move --kind 세미나 --season 27-1 --speaker 이찬 --to 5              # 5회로 옮기기
```

- `--rows`에는 회차마다 한 줄씩, 줄은 `;`이나 줄바꿈으로, 칸은 `|`로 나눕니다. 적지 않은 회차는 그대로 둡니다. 없던 회차는 날짜를 함께 주면 새로 만듭니다.
- 발표자마다 빈 발표가 하나씩 생기고, 발표자가 사이트에서 제목과 자료를 채웁니다. 채운 발표는 발표자를 따라 옮겨 가고, 말없이 지워지지 않습니다.
- 명단에 없는 발표자나 메모까지 넣으려면 `--input-json`으로 `rows`를 목록으로 줍니다. `schedule get --json`의 `rows`를 고쳐 그대로 넣어도 됩니다.

### 파일 올리기

발표자료와 프로젝트 사진처럼 사이트에서만 올리던 파일도 명령으로 올립니다. 파일을 받는 옵션에는 이 컴퓨터의 파일 경로를 줍니다.

```sh
aiku talks list --season 26-2 --kind 세미나 --number 12     # 발표 id 찾기
aiku talks files-add --talk <발표 id> --files slides.pdf appendix.pdf
aiku talks files-remove --talk <발표 id> --files slides.pdf
aiku projects files-set --project <프로젝트 id> --presentation final.pdf --images-add demo.png team.jpg
aiku projects files-set --project <프로젝트 id> --presentation none   # 발표자료 빼기
```

- 파일 여러 개는 옵션 하나 뒤에 이어 쓰거나(`--files a.pdf b.pdf`) 옵션을 되풀이합니다(`--files a.pdf --files b.pdf`). 파일 이름에 쉼표가 있어도 나누지 않습니다.
- 먼저 미리보기로 올릴 파일과 크기를 보여 주고 묻습니다. 실행하면 파일을 하나씩 올리고(파일마다 한 줄), 모두 올라간 뒤에 저장합니다. `--yes`는 묻는 것만 건너뜁니다. `--dry-run`은 미리보기만 보여 주고 파일은 올리지 않습니다.
- 파일이 없거나 폴더면 아무것도 보내기 전에 멈춥니다(`CLI_LOCAL`). 올리다 실패하면 그 파일 이름을 알려 주고 저장하지 않습니다(`CLI_UPLOAD`, 종료 코드 8). 먼저 올라간 파일은 어디에도 이어지지 않아 다음 날 저장소 정리 때 지워지므로, 같은 명령을 다시 실행하면 됩니다.
- 발표자료는 PDF, 사진은 gif, jpeg, jpg, png, webp만 받고 크기 제한은 사이트와 같습니다. 맞지 않으면 미리보기에서 서버가 거절합니다.
- 명령 화면(`aiku`)에서는 파일을 올리는 명령을 실행하지 않습니다. 터미널에서 실행합니다.

## › 연산

명령 하나가 연산 하나입니다. `members.find`는 `aiku members find`이고, MCP 도구로는 `members_find`입니다. 지금 61개가 있습니다.

| 영역            | 연산                                                                                                                                                                                                                                            |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 명단            | `members.find` `members.get` `members.roster` `members.add` `members.update` `members.remove`, `positions.list` `positions.set` `positions.remove`, `generations.add`                                                                           |
| 일정과 출석     | `seasons.resolve` `seasons.add`, `session_kinds.list`, `sessions.list` `sessions.add` `sessions.update` `sessions.remove`, `attendance.get` `attendance.set` `attendance.clear`                                                                 |
| 발표와 일정표   | `schedule.get` `schedule.set`, `talks.list` `talks.add` `talks.update` `talks.move` `talks.remove`, `talks.files_add` `talks.files_remove`                                                                                                      |
| 활동 점수       | `points.summary` `points.at_risk` `points.rules` `points.add` `points.remove` `points.reset`                                                                                                                                                    |
| 프로젝트와 태그 | `projects.list` `projects.get` `projects.add` `projects.update` `projects.remove` `projects.files_set`, `tags.list` `tags.rename` `tags.merge` `tags.remove`                                                                                    |
| 사이트          | `news.list` `news.add` `news.update` `news.remove`, `recruitment.current` `recruitments.add` `recruitments.update` `recruitments.remove`, `aikuthons.list` `aikuthons.add` `aikuthons.update` `aikuthons.awards_set` `aikuthons.organizers_set` |
| 기록            | `history.list` `history.undo` `history.clear`                                                                                                                                                                                                   |

쓰기 연산은 SQL처럼 집합에 한 번에 작동합니다. 회원은 `members`(이름이나 id 목록, 같은 이름이 여럿이면 `"이찬(7)"`) 또는
`generation`·`grade`·`all`로, 세션은 `numbers`(`3-4`, `1,3,5`)로 고릅니다. 명단에 없는 사람은 `guests`에 넣습니다.
모든 쓰기는 `dry_run`을 받아 바뀔 내용을 먼저 돌려주고, 실제로 저장하면 되돌릴 수 있는 한 묶음(`batch`)이 되어
`history.undo`로 통째로 되돌립니다. 위험도가 `high`인 연산은 예외로, 저장하면 되돌릴 수 없고 `batch`도 없습니다.
지금은 변경 기록을 영구히 비우는 `history.clear` 하나입니다.

파일을 받는 연산(`talks.files_add`, `projects.files_set`)은 카탈로그 설명에 `uploads`(`[{ "arg": "files", "many": true, "kind": "pdf" }]`)가 있습니다.
그 인자에는 파일마다 `{ name, bytes }`를 주고 `dry_run`으로 먼저 실행하면, 답의 `uploads`에 파일마다 서명된 `url`과 `path`가 옵니다.
파일을 그 `url`로 바로 PUT한 뒤, 같은 인자에 `path`를 채워 다시 실행하면 저장됩니다. 파일은 aiku.kr 서버를 거치지 않습니다.

## › 권한

연산마다 DB에 같은 이름의 함수(`ops.members_find` 등)가 있고, 그 함수가 실행하는 회원의 권한을 확인합니다. 권한은 네 단계입니다.

| 단계             | 할 수 있는 것                                                                                                                                                     |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **루트**         | 모든 것. 직책과 상관없이 유지됩니다.                                                                                                                              |
| **회장단**       | 최신 기수 회장·부회장. 루트 지정을 빼고 모든 것.                                                                                                                  |
| **기술학술부장** | 최신 기수. 회원 정보를 뺀 모든 것. 개인 기록(활동 점수, 출석, 리뷰, 프로필, 계정 연결, 학번, 변경 기록)은 읽지도 고치지도 못하고, 명단·직책·기수는 읽기만 합니다. |
| **학회원**       | 자기 것(`me`)과 공개 사이트에 나오는 것(시즌, 세션, 프로젝트, AIKUTHON, 모집, 태그, 캘린더)만 읽습니다.                                                           |

규칙은 aiku-page의 `supabase/migrations/20261221000030_access_levels.sql`(`ops.actor_can`) 한 곳에 있습니다.

## › 저장소 구성

```mermaid
flowchart LR
  aiku["aiku 명령"] --> gateway["aiku.kr<br/>/api/ops"]
  mcp["aiku-mcp<br/>(Claude, Codex)"] --> gateway
  core["@aiku/core<br/>연산 카탈로그"] -.-> gateway
  gateway --> db[("Supabase<br/>ops 함수")]
```

| 폴더                           | 무엇                                                                                                                                                                                                                             |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `packages/core` (`@aiku/core`) | 연산 카탈로그. 연산 하나의 이름, 입력 스키마(zod), 설명, 필요한 권한, 위험도, DB 함수를 `defineOp`로 정의합니다. CLI 명령과 MCP 도구([aiku-mcp](https://github.com/AIKU-Official/aiku-mcp))는 모두 이 카탈로그에서 만들어집니다. |
| `rust/` (`aiku`)               | `aiku` 명령. Windows, macOS, Linux에서 돌아가는 실행 파일 하나이고, aiku.kr에 로그인해 연산을 실행합니다.                                                                                                                        |
| `packages/cli` (`@aiku/cli`)   | 예전 TypeScript `aiku` 명령. 로컬 Supabase 스택에 바로 붙는 `--local`용으로 당분간 둡니다.                                                                                                                                       |
| `docs/`                        | 이 README의 그림.                                                                                                                                                                                                                |

연산이 실제로 실행되는 곳은 [aiku-page](https://github.com/AIKU-Official/aiku-page)의 `supabase/migrations`에 있는 `ops` 스키마 함수입니다. 스키마는 aiku-page에서만 바꿉니다.

## › 개발

이 저장소는 aiku-page의 `tools/aiku-cli`에 submodule로 들어 있습니다. 보통은 aiku-page에서 함께 작업합니다.

```sh
pnpm install
pnpm typecheck && pnpm test
pnpm build && node packages/cli/dist/aiku.mjs --version
```

`aiku`(Rust)는 `rust/`에 있습니다.

```sh
cd rust
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cargo run --example mock_gateway -- 4010            # 테스트용 가짜 aiku.kr (로그인은 두 번 기다린 뒤 승인)
AIKU_URL=http://127.0.0.1:4010 cargo run -- login --no-browser
```

명령 화면의 첫 화면은 `aiku/tests/snapshots/home.txt`에 글자로 남겨 두고 테스트가 비교합니다. 화면을 바꿨다면 `UPDATE_SNAPSHOTS=1 cargo test --test tui`로 다시 만듭니다.

README의 그림은 실제 명령 화면과 로고를 그대로 SVG로 그린 것입니다. 화면을 바꿨다면 다시 만듭니다.

```sh
cargo run --example screens -- tui ../docs
cargo run --example screens -- banner "aiku" "aiku" "고려대학교 딥러닝 학회 AIKU의 Command Line Interface" > ../docs/banner.svg
```

`docs/write.svg`는 터미널에 찍힌 출력을 `cargo run --example screens -- shell "aiku" < 출력.ansi`로 그린 것입니다. 이름은 늘 예시(홍길동)로 둡니다.

### 릴리스

`v*` 태그를 푸시하면 `.github/workflows/release.yml`이 여섯 가지 실행 파일을 만들어 Release에 올립니다. 그다음 [homebrew-aiku](https://github.com/AIKU-Official/homebrew-aiku)의 `Formula/aiku.rb`에서 `version`과 sha256 네 개를 그 Release의 `.sha256` 값으로 바꿉니다.

### 카탈로그

`packages/core/src/ops.types.ts`는 DB에서 만든 파일입니다. aiku-page에서 `pnpm db:types:ops`로 다시 만듭니다.
카탈로그의 `rpc`가 이 파일에 없는 함수를 가리키면 타입 검사가 실패합니다.

submodule 안에서 바꾼 것은 이 저장소에 먼저 커밋하고 푸시한 뒤, aiku-page에서 포인터를 커밋합니다.

예전 TypeScript 명령(`packages/cli`)은 로컬 스택에 바로 붙습니다: `aiku --local --as <회원 id> ...`. 연결 URL은 `AIKU_AGENT_DB_URL`이나 aiku-page에서 `pnpm db:agent:local`이 만드는 `.env.agent.local`에서 읽습니다.
