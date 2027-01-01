<div align="center">

<img src="docs/banner.svg" alt="AIKU Command Line Interface" width="100%" />

# aiku-cli

고려대학교 딥러닝 학회 **AIKU**의 운영 데이터를 조회하고 변경하는 Command Line Interface입니다.<br />
명단, 일정, 출석, 활동 점수, 발표, 프로젝트를 80개의 연산으로 관리합니다.

**[aiku.kr](https://aiku.kr)** · [aiku-page](https://github.com/AIKU-Official/aiku-page) · [aiku-mcp](https://github.com/AIKU-Official/aiku-mcp)

[![Release](https://img.shields.io/github/v/release/AIKU-Official/aiku-cli?label=release&color=21d081)](https://github.com/AIKU-Official/aiku-cli/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/AIKU-Official/aiku-cli/ci.yml?branch=main&label=CI)](https://github.com/AIKU-Official/aiku-cli/actions/workflows/ci.yml)
![Homebrew](https://img.shields.io/badge/Homebrew-tap-FBB040?logo=homebrew&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-ratatui-000000?logo=rust&logoColor=white)
![Platforms](https://img.shields.io/badge/macOS_·_Linux_·_Windows-1d1d1d)

</div>

```sh
brew install aiku-official/aiku/aiku   # 설치
aiku login                             # 인증
aiku                                   # TUI 실행
```

## › 주요 기능

| 기능                   | 설명                                                                                                                                                                        |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **TUI**                | 인자 없이 `aiku`를 실행하면 전체 화면 인터페이스가 열립니다. 명령 탐색, 자동 완성, 실행 이력을 지원합니다.                                                                  |
| **집합 단위 연산**     | 회원과 회차를 집합으로 지정하여 단일 명령으로 일괄 처리합니다.                                                                                                              |
| **사전 검증(dry run)** | 쓰기 연산은 변경 대상과 변경 행 수를 먼저 출력하고, 확인 후에만 저장합니다.                                                                                                 |
| **배치 단위 롤백**     | 각 쓰기는 하나의 배치로 기록되며 `aiku history undo`로 롤백합니다. `history clear`, `calendar renew`, `signups reject`, `roots transfer`는 예외로 롤백을 지원하지 않습니다. |
| **권한 검증**          | 모든 연산의 권한은 데이터베이스에서 검증합니다.                                                                                                                             |
| **자동화**             | JSON 출력(`--json`)과 오류 유형별 종료 코드를 제공합니다.                                                                                                                   |

## › 화면

<img src="docs/home.svg" alt="aiku TUI 기본 화면: 명령 목록, 명령 설명, 입력창" width="100%" />

| 자동 완성                                                                          | 실행 결과                                                        |
| ---------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| <img src="docs/complete.svg" alt="points 영역의 동작을 제안하는 자동 완성 화면" /> | <img src="docs/result.svg" alt="세미나 일정표 조회 결과 화면" /> |

셸에서 쓰기 연산을 실행할 때의 사전 검증 출력은 다음과 같습니다.

<img src="docs/write.svg" alt="활동 점수 감점의 대상과 변경 행 수를 출력하고 실행 여부를 확인하는 화면" width="100%" />

<sub>화면의 이름과 값은 예시 데이터입니다.</sub>

## › 설치

### Homebrew (macOS, Linux)

```sh
brew install aiku-official/aiku/aiku
brew upgrade aiku                      # 업데이트
```

최초 설치 시에는 tap을 포함한 전체 이름을 지정해야 합니다. 이후에는 `aiku`로 지정할 수 있습니다.

### 바이너리

[Releases](https://github.com/AIKU-Official/aiku-cli/releases)에서 플랫폼에 해당하는 아카이브를 내려받아 압축을 해제하고, 실행 파일을 `PATH`에 포함된 디렉터리에 배치합니다. 각 아카이브에는 `.sha256` 체크섬이 제공됩니다.

| 플랫폼                | 아카이브                                        |
| --------------------- | ----------------------------------------------- |
| macOS (Apple silicon) | `aiku-<버전>-aarch64-apple-darwin.tar.gz`       |
| macOS (Intel)         | `aiku-<버전>-x86_64-apple-darwin.tar.gz`        |
| Linux (x86_64)        | `aiku-<버전>-x86_64-unknown-linux-musl.tar.gz`  |
| Linux (ARM64)         | `aiku-<버전>-aarch64-unknown-linux-musl.tar.gz` |
| Windows (x86_64)      | `aiku-<버전>-x86_64-pc-windows-msvc.zip`        |
| Windows (ARM64)       | `aiku-<버전>-aarch64-pc-windows-msvc.zip`       |

macOS에서 실행이 차단되는 경우 `xattr -d com.apple.quarantine ./aiku`로 격리 속성을 제거합니다.

### 소스 빌드

Rust 툴체인이 필요합니다. `rust/` 디렉터리에서 `cargo install --path aiku`를 실행합니다.

## › 인증

```sh
aiku login                # 브라우저 인증
aiku login --no-browser   # 인증 주소만 출력
aiku whoami               # 인증된 회원과 권한 조회
aiku logout               # 토큰 폐기 및 로컬 자격 증명 삭제
```

OAuth 2.0 Device Authorization Grant를 사용합니다. 터미널에 출력된 코드(예: `WDJB-MJHT`)가 aiku.kr의 승인 화면에 표시된 코드와 일치하는지 확인한 후 승인합니다. 명단에 등록되고 사이트 계정이 연결된 일반 권한 이상의 회원만 승인할 수 있으며, 권한이 외부로 변경되면 기존 연결도 사용할 수 없습니다.

자격 증명은 다음 경로에 소유자 전용 권한으로 저장되며, aiku-mcp의 stdio 모드와 공유됩니다. 액세스 토큰은 자동으로 갱신되고, 갱신에 실패하면 재인증이 필요합니다.

| 플랫폼  | 경로                                                  |
| ------- | ----------------------------------------------------- |
| macOS   | `~/Library/Application Support/aiku/credentials.json` |
| Linux   | `~/.config/aiku/credentials.json`                     |
| Windows | `%APPDATA%\aiku\credentials.json`                     |

## › 사용법

```sh
aiku <area> [sub-area] <action> [options]
```

```sh
aiku --help                                                          # 실행 가능한 명령 조회
aiku members find --query "홍"                                       # 회원 검색
aiku members get --member "홍길동" --generation 8 --json             # JSON 출력
aiku points at-risk --season 26-2 --kind seminar                     # 재이수 기준 해당 회원 조회
aiku points add --generation 7 --points -1 --title "세미나 무단 불참"   # 기수 단위 감점
aiku points reset --through 26-2                                     # 26-2까지의 활동 점수 초기화
aiku attendance take --season 26-2 --kind seminar --number 3 \
  --absent "홍길동, 김철수"                                          # 출석부 기록 (나머지 대상자는 출석)
aiku attendance set --season 26-2 --kind seminar --numbers 3-4 \
  --members "홍길동, 김철수" --status excused_absent --reason "수업" # 복수 회차의 출결 변경
aiku history undo --batch <id>                                       # 배치 롤백
```

명령, 옵션, 선택 값은 모두 소문자 영어로 지정하며, 하나의 용어는 하나의 대상만 가리킵니다. 이름, 제목, 사유 등 사용자가 입력하는 문자열은 예외입니다.

| 인자                 | 값                                                                                                                                                                                                                                                                                 |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `season`, `through`  | `26-1`, `26-summer`, `26-2`, `26-winter`                                                                                                                                                                                                                                           |
| `kind`               | `deepintodeep`, `juniormomentum`, `momentum`, `seminar`, `networkingday`, `ot`, `mt`, `hyskai`, `invitedtalk`, `homecoming`, `juniorthon`, `aikuthon`, `jointcontest`, `conference`, `afterparty`, `academic`, `holiday`, `notice`                                                 |
| `program`            | `deepintodeep`, `momentum`, `seminar`, `networkingday`, `aikuthon`, `conference`                                                                                                                                                                                                   |
| `status`             | `present`, `late`, `excused_late`, `absent`, `excused_absent`                                                                                                                                                                                                                      |
| `grade`, `set_grade` | `junior`, `senior`, `active_ob`, `ob`                                                                                                                                                                                                                                              |
| `title` (직책)       | `president`, `vice_president`, `planning_lead`, `finance_lead`, `relations_lead`, `publicity_lead`, `tech_lead`, `planning_member`, `finance_member`, `relations_member`, `publicity_member`, `tech_member`. 기수는 콜론 뒤에 지정하며 생략 시 현재 기수입니다(예: `president:9`). |
| `level` (권한)       | `external`, `general`, `tech`, `presidency`, `root`(조회 전용)                                                                                                                                                                                                                     |
| `track`, `tracks`    | `cv`, `nlp`, `rl`                                                                                                                                                                                                                                                                  |
| `rule`               | 활동 점수 규칙의 코드. `aiku points rules`로 조회합니다.                                                                                                                                                                                                                           |

값의 형식은 다음과 같습니다.

- **값 삭제:** 도움말에 `|null`로 표시되는 옵션은 `null` 또는 `none`을 지정하면 값이 삭제됩니다. 비고와 같이 필수가 아닌 문자열은 빈 값(`""`)으로 삭제합니다.
- **JSON 배열:** `--numbers`, `--rows`와 같이 여러 항목을 문자열로 받는 옵션은 `"[1,3,5]"` 형식의 JSON 배열도 지원합니다.
- **하이픈으로 시작하는 문자열:** `--title "- 1차 공지"`와 같이 그대로 지정할 수 있습니다. `--word`와 같이 옵션 형식인 문자열은 값이 누락된 것으로 처리하므로 `--input-json`으로 전달합니다.

### 공통 옵션

| 옵션                  | 설명                                                                                 |
| --------------------- | ------------------------------------------------------------------------------------ |
| `--json`              | 결과를 한 줄의 JSON으로 출력합니다. 오류는 `{"error":{"code","detail"}}` 형식입니다. |
| `--dry-run`           | 변경 내용만 출력하고 저장하지 않습니다.                                              |
| `-y`, `--yes`         | 확인 절차를 생략합니다. 비대화형 환경에서 쓰기 연산을 실행하려면 필수입니다.         |
| `--input-json <json>` | 전체 인자를 JSON 객체로 전달합니다. 개별 옵션이 우선합니다.                          |

| 환경 변수         | 기본값                | 설명                                                                          |
| ----------------- | --------------------- | ----------------------------------------------------------------------------- |
| `AIKU_URL`        | `https://aiku.kr`     | 게이트웨이 주소. 로컬 개발 시 `http://localhost:3000`을 지정합니다.           |
| `AIKU_CONFIG_DIR` | [인증](#-인증)의 경로 | 자격 증명을 저장하는 디렉터리. aiku-mcp의 stdio 모드에도 동일하게 적용됩니다. |
| `AIKU_CACHE_DIR`  | 플랫폼의 캐시 경로    | 명령 목록을 캐시하는 디렉터리                                                 |

명령 목록은 게이트웨이(`GET /api/ops`)에서 조회하여 캐시하므로 `--help`는 오프라인에서도 동작합니다. 캐시에 없는 명령이나 옵션을 지정하면 목록을 한 번 다시 조회합니다. 셸 자동 완성 스크립트는 `aiku completions <bash|zsh|fish|powershell|elvish>`로 생성합니다.

### TUI

| 키      | 동작                               |
| ------- | ---------------------------------- |
| `Tab`   | 영역, 동작, 옵션, 값의 자동 완성   |
| `↑` `↓` | 실행 이력 탐색                     |
| `Enter` | 명령 실행 또는 인자 입력 양식 열기 |
| `Esc`   | 입력창과 명령 목록 간 포커스 전환  |
| `/`     | 명령 목록 검색                     |

입력창은 셸과 동일한 문법을 사용하며 `aiku` 접두어는 생략할 수 있습니다. 필수 인자가 누락되면 입력 양식이 열립니다. 양식에서 값을 비워 저장하려면 `""`를 입력합니다. 내장 명령은 `help`, `whoami`, `clear`, `login`, `logout`, `quit`입니다. 권한이 없는 명령은 `권한 없음`으로 표시됩니다.

쓰기 연산은 실행 전에 경고, 변경 대상, 삭제되는 항목을 먼저 표시합니다. `y`를 입력한 경우에만 저장하고, `n` 또는 `Esc`로 취소하며, 내용이 길면 `↑` `↓`로 스크롤합니다.

### 종료 코드

| 코드 | 오류                                                             | 설명                                                                                                                                                                                                 |
| ---- | ---------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `2`  |                                                                  | 명령 구문 오류                                                                                                                                                                                       |
| `3`  |                                                                  | 인증 필요                                                                                                                                                                                            |
| `4`  | `OPS_FORBIDDEN`                                                  | 권한 부족                                                                                                                                                                                            |
| `5`  | `OPS_NOT_FOUND`                                                  | 대상 없음                                                                                                                                                                                            |
| `6`  | `OPS_AMBIGUOUS`                                                  | 동명이인 등으로 대상이 특정되지 않음. 기수(`generation`) 또는 id를 지정합니다.                                                                                                                       |
| `7`  | `OPS_INVALID_ARGS`                                               | 유효하지 않은 인자                                                                                                                                                                                   |
| `8`  | `OPS_UNAVAILABLE`, `CLI_NETWORK`, `CLI_UNANSWERED`, `CLI_UPLOAD` | 서버 또는 파일 저장소 연결 실패. `CLI_UNANSWERED`는 요청을 보낸 후 응답을 받지 못한 경우로, 쓰기 연산은 이미 저장되었을 수 있으므로 재실행하기 전에 조회 명령 또는 `aiku history list`로 확인합니다. |
| `9`  |                                                                  | 쓰기 연산이 확인되지 않아 실행하지 않음                                                                                                                                                              |

### 일정표

세미나와 모멘텀의 일정표는 별도로 저장하지 않고 세션과 발표 데이터에서 생성합니다. 따라서 변경 사항은 사이트의 일정표, 회차 카드, 캘린더에 함께 반영됩니다.

```sh
aiku schedule get --kind seminar --season 26-2
aiku schedule set --kind seminar --season 27-1 \
  --rows "1 2027-03-04 | 홍길동, 김철수; 2 2027-03-11 | 이영희"
aiku schedule set --kind momentum --season 27-winter --tracks cv,nlp \
  --rows "1 2027-01-14 | cv: 홍길동 | nlp: 이영희"
aiku talks move --kind seminar --season 27-1 --speaker "홍길동" --swap-with "이영희"   # 발표 순서 교환
aiku talks move --kind seminar --season 27-1 --speaker "홍길동" --to 5                # 5회로 이동
```

- `--rows`의 행은 `;` 또는 줄바꿈으로, 열은 `|`로 구분합니다. 명시하지 않은 회차는 변경하지 않으며, 존재하지 않는 회차는 날짜를 지정하면 생성합니다.
- 발표자마다 빈 발표가 생성되며, 제목과 발표자료는 발표자가 사이트에서 등록합니다. 내용이 등록된 발표는 발표자와 함께 이동하고 자동으로 삭제되지 않습니다.
- 명단에 없는 발표자와 비고는 `--input-json`의 `rows` 배열로 지정합니다. `schedule get --json`이 반환하는 `rows`와 동일한 형식입니다.

### 전체 일정

정기 활동, 행사, 공휴일, 학사일정, 공지와 AIKUTHON 일정을 기간으로 조회합니다. Dashboard의 캘린더와 동일한 일정입니다.

```sh
aiku calendar list                                       # 오늘부터 한 달
aiku calendar list --from 2027-01-12 --to 2027-02-28     # 기간 지정
```

### TODO와 캘린더 구독

로그인한 회원 본인에 대한 명령이며, 일반 권한부터 사용할 수 있습니다.

```sh
aiku todo list          # 발표자료 미등록 발표, 7일 이내의 출석 대상 일정
aiku calendar link      # Google 캘린더, Apple 캘린더에 추가할 구독 주소
aiku calendar renew     # 새 주소 발급, 기존 주소 폐기
```

구독 주소는 별도의 인증 없이 열리므로 다른 사람에게 공유하지 않아야 합니다.

### 파일 업로드

파일을 받는 옵션에는 로컬 파일 경로를 지정합니다.

```sh
aiku talks list --season 26-2 --kind seminar --number 12     # 발표 id 조회
aiku talks files-add --talk <talk-id> --files slides.pdf appendix.pdf
aiku talks files-remove --talk <talk-id> --files slides.pdf
aiku projects files-set --project <project-id> --presentation final.pdf --images-add demo.png team.jpg
aiku projects files-set --project <project-id> --presentation none   # 발표자료 제거
```

- **복수 파일:** 하나의 옵션에 나열하거나(`--files a.pdf b.pdf`) 옵션을 반복합니다(`--files a.pdf --files b.pdf`).
- **처리 순서:** 사전 검증, 확인, 파일 업로드, 저장 순으로 진행하며, 모든 파일의 업로드가 완료된 후에 저장합니다.
- **오류 처리:** 경로가 유효하지 않으면 요청 전에 중단합니다(`CLI_LOCAL`). 업로드에 실패하면 저장하지 않습니다(`CLI_UPLOAD`). 참조되지 않는 파일은 저장소 정리 작업에서 삭제되므로 동일한 명령을 재실행할 수 있습니다.
- **허용 형식:** 발표자료는 PDF, 이미지는 GIF, JPEG, PNG, WebP를 지원합니다. 크기 제한은 사이트와 동일합니다.
- **제약:** TUI에서는 파일 업로드 연산을 지원하지 않습니다.

## › 연산

명령과 연산은 일대일로 대응합니다. `points.at_risk` 연산은 CLI에서 `aiku points at-risk`, MCP에서 `points_at_risk` 도구로 제공됩니다.

| 영역            | 연산                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 명단            | `members.find` `members.get` `members.roster` `members.add` `members.update` `members.remove`, `positions.list` `positions.set` `positions.remove`, `generations.add`, `signups.list` `signups.approve` `signups.reject`, `access.list` `access.set` `roots.transfer`                                                                                                                                                                                                                                                         |
| 일정과 출석     | `seasons.resolve` `seasons.add`, `calendar.list`, `session_kinds.list`, `sessions.list` `sessions.add` `sessions.update` `sessions.remove`, `attendance.get` `attendance.take` `attendance.set` `attendance.clear`                                                                                                                                                                                                                                                                                                            |
| 발표와 일정표   | `schedule.get` `schedule.set` `schedule.meetings_get` `schedule.meetings_set`, `talks.list` `talks.add` `talks.update` `talks.move` `talks.remove`, `talks.files_add` `talks.files_remove`                                                                                                                                                                                                                                                                                                                                    |
| 활동 점수       | `points.summary` `points.at_risk` `points.rules` `points.add` `points.remove` `points.reset`                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| 프로젝트와 태그 | `projects.list` `projects.get` `projects.add` `projects.update` `projects.remove` `projects.files_set`, `tags.list` `tags.rename` `tags.merge` `tags.remove`                                                                                                                                                                                                                                                                                                                                                                  |
| 사이트          | `publications.list` `publications.stats` `publications.add` `publications.update` `publications.remove`, `news.list` `news.add` `news.update` `news.remove`, `recruitment.current` `recruitments.list` `recruitments.add` `recruitments.update` `recruitments.remove`, `days.list`, `transition.get` `transition.active_ob_set` `transition.members_set` `transition.sessions_set` `transition.run`, `aikuthons.list` `aikuthons.add` `aikuthons.update` `aikuthons.awards_set` `aikuthons.organizers_set` `aikuthons.remove` |
| 기록과 현황     | `history.list` `history.undo` `history.clear`, `overview.stats`                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| 본인            | `todo.list`, `calendar.link` `calendar.renew`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |

### 대상 지정

| 인자                         | 설명                                                                                                                                     |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `members`                    | 회원 이름 또는 id 목록. 동명이인은 `"홍길동(7)"` 형식 또는 `generation`으로 기수를 지정합니다. `grade`, `all`과 함께 사용할 수 없습니다. |
| `generation`, `grade`, `all` | 조건에 해당하는 회원 전체. `generation`과 `all`은 `include_ob`를 지정해야 OB를 포함합니다.                                               |
| `numbers`                    | 세션 회차. 범위(`3-4`)와 목록(`1,3,5`)을 지원합니다.                                                                                     |
| `guests`                     | 명단에 없는 참가자                                                                                                                       |

### 쓰기 연산

- 모든 쓰기 연산은 `dry_run`을 지원하며, 저장 결과로 배치 식별자(`batch`)를 반환합니다.
- 등급, 직책, 권한의 규칙에 맞지 않는 변경은 거부하지 않고 결과의 `warnings`로 안내합니다. 규칙은 데이터베이스의 `ops.member_conflicts`에 정의되어 있으며 사이트, CLI, MCP에 동일하게 적용됩니다.
- 위험도가 `high`인 연산은 롤백할 수 없으며 `batch`를 반환하지 않습니다. 변경 기록을 영구 삭제하는 `history.clear`, 캘린더 구독 주소를 교체하는 `calendar.renew`, 가입 요청을 삭제하는 `signups.reject`, 루트 권한을 이전하는 `roots.transfer`가 이에 해당합니다.
- `calendar.renew`는 변경 기록에 남지 않으므로 `batch`를 반환하지 않으며, 폐기된 구독 주소는 복구할 수 없습니다.
- 파일을 받는 연산은 카탈로그에 `uploads`를 선언합니다. `dry_run` 요청에 파일별 `{ name, bytes }`를 전달하면 서명된 `url`과 `path`를 반환하고, 클라이언트가 해당 `url`에 파일을 PUT한 후 `path`를 포함하여 재요청하면 저장됩니다. 파일은 aiku.kr 서버를 경유하지 않습니다.

## › 권한

각 연산은 데이터베이스의 동명 함수(예: `ops.members_find`)로 실행되며, 해당 함수가 요청한 회원의 권한을 검증합니다. 모든 접근은 직책이나 등급이 아니라 회원마다 하나씩 가진 권한으로 결정됩니다.

| 권한             | `level`      | 범위                                                                                                                                                                                                   | 유효 기간        |
| ---------------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------- |
| **외부**         | `external`   | 대외용 홈페이지와 본인 계정, 프로필. CLI와 MCP는 이용할 수 없습니다.                                                                                                                                   | 변경 시까지      |
| **일반**         | `general`    | 본인의 TODO와 캘린더 구독 주소(`me`)의 조회와 재발급, 학회 정보(시즌, 세션, 프로젝트, AIKUTHON, 리크루팅 일정, 논문, 소식, 태그, 캘린더)의 조회                                                        | 변경 시까지      |
| **기술학술부장** | `tech`       | 회원 정보를 제외한 전체 권한. 리크루팅 회차의 조회와 변경을 포함합니다. 개인 기록(활동 점수, 출석, 프로필, 계정 연결, 학번, 변경 기록)에는 접근할 수 없고, 명단, 직책, 기수, 권한은 조회만 가능합니다. | 기수의 재임 기간 |
| **회장단**       | `presidency` | 변경 기록 전체 삭제와 루트 이전을 제외한 전체 권한                                                                                                                                                     | 기수의 재임 기간 |
| **루트**         | `root`       | 전체 권한                                                                                                                                                                                              | 이전 시까지      |

- **외부와 일반**: 회원은 추가될 때 등급에 따라 외부(OB) 또는 일반(주니어, 시니어, 활동 OB) 권한을 가지며, 등급이 OB로 변경되거나 OB에서 다른 등급으로 변경될 때 다시 지정됩니다. `access.set`으로 언제든 변경할 수 있습니다.
- **기술학술부장과 회장단**: 한 기수의 재임 기간에만 유효하며 다음 기수의 권한 전환일(`handover_day`)에 자동으로 종료됩니다. 리크루팅은 별도의 권한 없이 기술학술부장 이상의 권한을 가진 회원이 관리합니다.
- **권한의 전환**: 공동 권한 시작일(`shared_rights_day`)부터 최종합격자 발표일(`recruiting_final_day`)까지 현재 기수와 차기 기수에 배정된 권한이 모두 적용되고, 권한 전환일부터는 차기 기수에 배정된 권한만 적용됩니다. 권한 전환일은 직접 지정하지 않으며 `recruitments.update`로 지정한 최종합격자 발표일에 따라 결정됩니다. 최종합격자 발표일이 지정되지 않은 동안 권한은 전환되지 않습니다. 리크루팅 회차가 없는 기수의 권한은 첫 시즌 시작일에 전환됩니다.
- **직책과의 관계**: 직책 자체에는 권한이 없습니다. `positions.set`으로 회장 또는 부회장을 지정하면 회장단 권한이, 기술학술부장을 지정하면 기술학술부장 권한이 해당 기수에 함께 배정되며, `access.set`으로 변경할 수 있습니다. 차기 기수에 미리 배정된 권한은 공동 권한 시작일부터 적용됩니다.
- **직책의 기수**: 직책은 `president:9`(9기 회장)와 같이 코드와 기수로 표시합니다. `aiku positions set --member "홍길동" --title president:9`로 지정하며, 기수를 생략하면 현재 기수의 직책입니다. 차기 기수의 직책도 미리 지정할 수 있고, 사이트에서는 운영자 페이지의 이임 탭에서 지정합니다. 권한 전환일이 되면 별도의 변경 없이 차기 기수가 현재 기수가 됩니다.
- **루트**: 한 명이며, 루트 본인이 `roots.transfer`로 이전할 때만 변경됩니다.

권한 규칙은 aiku-page의 `supabase/migrations`(`member_levels`, `ops.actor_can`)에 정의되어 있습니다.

### 공식 날짜

학회의 공식 날짜는 모든 연산의 인자와 결과에서 하나의 이름으로 사용합니다. `aiku days list`로 한 기수의 날짜를 조회합니다.

| 이름                   | 날짜              | 결정 방식                                                  |
| ---------------------- | ----------------- | ---------------------------------------------------------- |
| `recruiting_start_day` | 리크루팅 시작일   | `recruitments.add`, `recruitments.update`로 지정           |
| `recruiting_close_day` | 리크루팅 마감일   | `recruitments.add`, `recruitments.update`로 지정           |
| `recruiting_final_day` | 최종합격자 발표일 | `recruitments.add`, `recruitments.update`로 지정           |
| `ot_day`               | OT                | 캘린더의 OT 일정(`kind`가 `ot`)                            |
| `shared_rights_day`    | 공동 권한 시작일  | `recruiting_start_day`와 동일                              |
| `handover_day`         | 권한 전환일       | `recruiting_final_day`의 다음 날                           |
| `season_start_day`     | 시즌 시작일       | `ot_day`와 동일. OT를 등록하기 전에는 1월 1일 또는 7월 1일 |

## › 아키텍처

```mermaid
flowchart LR
  aiku["aiku"] --> gateway["aiku.kr<br/>/api/ops"]
  mcp["aiku-mcp"] --> gateway
  core["@aiku/core<br/>연산 카탈로그"] -.-> gateway
  gateway --> db[("Supabase<br/>ops 함수")]
```

| 경로                           | 설명                                                                                                                                                       |
| ------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `packages/core` (`@aiku/core`) | 연산 카탈로그. 이름, 입력 스키마(zod), 설명, 명령 예시, 권한, 위험도, DB 함수를 `defineOp`로 정의합니다. CLI 명령과 MCP 도구는 이 카탈로그에서 생성됩니다. |
| `rust/` (`aiku`)               | CLI 및 TUI 구현. 단일 실행 파일로 배포합니다.                                                                                                              |
| `packages/cli` (`@aiku/cli`)   | 이전 TypeScript 구현. 로컬 Supabase 스택에 직접 연결하는 `--local` 용도로 유지합니다.                                                                      |
| `docs/`                        | README 이미지                                                                                                                                              |

`ops` 함수를 포함한 데이터베이스 스키마는 [aiku-page](https://github.com/AIKU-Official/aiku-page)의 `supabase/migrations`에서 관리합니다.

## › 개발

이 저장소는 aiku-page의 submodule(`tools/aiku-cli`)이며, aiku-page 워크스페이스에서 개발하는 것을 권장합니다. 변경 사항은 이 저장소에 먼저 푸시한 후 aiku-page의 submodule 포인터를 갱신합니다.

```sh
pnpm install
pnpm typecheck && pnpm test
pnpm build && node packages/cli/dist/aiku.mjs --version
```

```sh
cd rust
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cargo run --example mock_gateway -- 4010            # 테스트용 게이트웨이
AIKU_URL=http://127.0.0.1:4010 cargo run -- login --no-browser
```

- **타입:** `packages/core/src/ops.types.ts`는 aiku-page에서 `pnpm db:types:ops`로 생성합니다. 카탈로그의 `rpc`가 존재하지 않는 함수를 참조하면 타입 검사가 실패합니다.
- **스냅샷:** TUI 기본 화면은 `aiku/tests/snapshots/home.txt`와 비교합니다. `UPDATE_SNAPSHOTS=1 cargo test --test tui`로 갱신합니다.
- **로컬 스택:** `packages/cli`는 `aiku --local --as <member-id>`로 실행합니다. 연결 주소는 `AIKU_AGENT_DB_URL` 또는 aiku-page의 `pnpm db:agent:local`이 생성하는 `.env.agent.local`에서 읽습니다.

### README 이미지

README 이미지는 실제 TUI 화면과 로고를 SVG로 렌더링한 결과입니다. `tui`는 캐시된 카탈로그(`AIKU_CACHE_DIR`로 변경 가능)를 사용합니다. UI 변경 시 다음 명령으로 재생성합니다.

```sh
cargo run --example screens -- tui ../docs
cargo run --example screens -- banner "aiku" "aiku" "고려대학교 딥러닝 학회 AIKU의 Command Line Interface" > ../docs/banner.svg
cargo run --example screens -- shell "aiku" < output.ansi > ../docs/write.svg   # 터미널 출력(ANSI) 렌더링
```

### 릴리스

1. `rust/aiku/Cargo.toml`의 `version`을 갱신하고 `v*` 태그를 푸시합니다. `.github/workflows/release.yml`이 6개 플랫폼의 바이너리를 빌드하여 Release에 게시합니다.
2. [homebrew-aiku](https://github.com/AIKU-Official/homebrew-aiku)의 `Formula/aiku.rb`에서 `version`과 4개의 `sha256`을 Release의 체크섬으로 갱신합니다.
