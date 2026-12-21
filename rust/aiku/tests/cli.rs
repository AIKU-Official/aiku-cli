//! The `aiku` binary against the mock gateway: sign-in, commands, errors, cache, refresh.

mod support;

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};
use support::{Mock, Options};

struct Env {
    dir: tempfile::TempDir,
    url: String,
}

impl Env {
    fn new(mock: &Mock) -> Env {
        Env {
            dir: tempfile::tempdir().unwrap(),
            url: mock.url.clone(),
        }
    }

    fn config(&self) -> PathBuf {
        self.dir.path().join("config")
    }

    fn cache(&self) -> PathBuf {
        self.dir.path().join("cache")
    }

    fn credentials(&self) -> PathBuf {
        self.config().join("credentials.json")
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_aiku"))
            .args(args)
            .env("AIKU_URL", &self.url)
            .env("AIKU_CONFIG_DIR", self.config())
            .env("AIKU_CACHE_DIR", self.cache())
            .env("AIKU_NO_BROWSER", "1")
            .env("NO_COLOR", "1")
            .env_remove("COLORTERM")
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    /// Writes a sign-in as `aiku login` would, with the mock's pre-issued tokens.
    fn sign_in(&self, expires_at: &str) {
        std::fs::create_dir_all(self.config()).unwrap();
        let creds = json!({
            "base_url": self.url, "access_token": "access-0", "refresh_token": "refresh-0",
            "expires_at": expires_at,
            "member": { "id": "00000000-0000-4000-8000-000000000001", "name": "홍길동", "level": "president" }
        });
        std::fs::write(self.credentials(), creds.to_string()).unwrap();
    }

    fn signed_in(mock: &Mock) -> Env {
        let env = Env::new(mock);
        env.sign_in("2999-01-01T00:00:00Z");
        env
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn login_polls_until_approved_and_saves_private_credentials() {
    let mock = Mock::start(Options::default());
    let env = Env::new(&mock);
    let output = env.run(&["login", "--no-browser"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains(support::USER_CODE), "{out}");
    assert!(out.contains("https://aiku.kr/cli?code=WDJB-MJHT"), "{out}");
    assert!(
        out.contains("홍길동(7기, 회장단)으로 로그인했습니다"),
        "{out}"
    );
    assert_eq!(mock.state().polls, 3, "two pending answers, then tokens");
    let device = mock.state().device_forms[0].clone();
    assert!(device
        .iter()
        .any(|(k, v)| k == "device_name" && v.contains("aiku")));

    let creds = read_json(&env.credentials());
    assert_eq!(creds["base_url"], env.url);
    assert_eq!(creds["access_token"], "access-1");
    assert_eq!(creds["refresh_token"], "refresh-1");
    assert_eq!(creds["member"]["name"], "홍길동");
    assert_eq!(creds["member"]["level"], "president");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(env.credentials())
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    mock.stop();
}

#[test]
fn login_honours_slow_down_and_reports_a_refusal() {
    let mock = Mock::start(Options {
        pending_polls: 0,
        slow_down_first: true,
        deny: true,
        ..Default::default()
    });
    let env = Env::new(&mock);
    let started = std::time::Instant::now();
    let output = env.run(&["login", "--no-browser", "--json"]);
    // First poll after 1 s says slow_down; the next waits 1 + 5 s.
    assert!(started.elapsed().as_secs() >= 6, "{:?}", started.elapsed());
    assert_eq!(output.status.code(), Some(3));
    let answer: Value = serde_json::from_str(stdout(&output).trim()).unwrap();
    assert_eq!(answer["error"]["code"], "CLI_LOGIN_FAILED");
    assert!(answer["error"]["detail"].as_str().unwrap().contains("거절"));
    assert!(!env.credentials().exists());
    mock.stop();
}

#[test]
fn commands_without_a_sign_in_say_to_log_in() {
    let mock = Mock::start(Options::default());
    let env = Env::new(&mock);
    let output = env.run(&["members", "find", "--query", "홍"]);
    assert_eq!(output.status.code(), Some(3));
    assert!(
        stderr(&output).contains("aiku login"),
        "{}",
        stderr(&output)
    );
    let output = env.run(&["members", "find", "--json"]);
    let answer: Value = serde_json::from_str(stdout(&output).trim()).unwrap();
    assert_eq!(answer["error"]["code"], "UNAUTHENTICATED");
    // Help without a sign-in lists the sign-in commands and says how to start.
    let output = env.run(&["--help"]);
    assert!(output.status.success());
    assert!(stdout(&output).contains("aiku login"));
    mock.stop();
}

#[test]
fn a_read_command_prints_a_table_or_json() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let output = env.run(&["members", "find", "--query", "홍"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines[0].starts_with("id"), "{out}");
    assert!(out.contains("홍길동") && out.contains("홍길순"), "{out}");
    assert!(out.contains("2건"), "{out}");

    let output = env.run(&["members", "find", "--query", "홍", "--json"]);
    let answer: Value = serde_json::from_str(stdout(&output).trim()).unwrap();
    assert_eq!(answer.as_array().unwrap().len(), 2);
    assert_eq!(answer[0]["name"], "홍길동");
    assert_eq!(
        mock.state().calls.last().unwrap(),
        &("members.find".to_string(), json!({ "query": "홍" }))
    );
    mock.stop();
}

#[test]
fn an_object_prints_as_key_value_lines() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let output = env.run(&["members", "get", "--member", "홍길동", "--generation", "7"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("name        홍길동"), "{out}");
    assert!(out.contains("projects 2건"), "{out}");
    mock.stop();
}

#[test]
fn errors_print_the_code_with_the_korean_detail() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    // Hidden from help, but still runnable: the gateway refuses it.
    let output = env.run(&["history", "list"]);
    assert_eq!(output.status.code(), Some(4));
    let err = stderr(&output);
    assert!(
        err.contains("OPS_FORBIDDEN") && err.contains("권한이 없습니다"),
        "{err}"
    );
    let output = env.run(&["history", "list", "--json"]);
    assert_eq!(output.status.code(), Some(4));
    let answer: Value = serde_json::from_str(stdout(&output).trim()).unwrap();
    assert_eq!(answer["error"]["code"], "OPS_FORBIDDEN");

    let output = env.run(&["members", "get", "--member", "홍"]);
    assert_eq!(output.status.code(), Some(6));
    assert!(stderr(&output).contains("홍길순(9기)"));
    mock.stop();
}

#[test]
fn usage_errors_are_korean() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let output = env.run(&["members", "find"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("꼭 줘야 하는 값이 빠졌습니다: --query"),
        "{}",
        stderr(&output)
    );
    let output = env.run(&["members", "roster", "--grade", "freshman"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("junior, senior, ob"),
        "{}",
        stderr(&output)
    );
    let output = env.run(&["members", "find", "--query", "a", "--generation", "여덟"]);
    assert!(
        stderr(&output).contains("정수를 넣어 주세요"),
        "{}",
        stderr(&output)
    );
    let output = env.run(&["memers"]);
    assert!(
        stderr(&output).contains("혹시 `members`"),
        "{}",
        stderr(&output)
    );
    mock.stop();
}

#[test]
fn help_lists_allowed_commands_and_works_offline_from_the_cache() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let output = env.run(&["--help"]);
    let out = stdout(&output);
    assert!(
        out.contains("members") && out.contains("recruitment"),
        "{out}"
    );
    assert!(
        !out.contains("history"),
        "forbidden areas are hidden: {out}"
    );
    assert!(out.contains("권한이 없는 명령 2개는 숨겼습니다"), "{out}");
    let output = env.run(&["points", "--help"]);
    assert!(
        stdout(&output).contains("entries"),
        "three-word commands: {}",
        stdout(&output)
    );
    mock.stop();

    // The gateway is gone; help still comes from the cache.
    let output = env.run(&["members", "find", "--help"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("--query") && out.contains("(필수)"), "{out}");
    assert!(out.contains("김씨 성 가진 8기 찾아줘"), "{out}");
}

#[test]
fn a_stale_cache_is_revalidated_with_its_etag() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    assert!(env.run(&["--help"]).status.success());
    assert_eq!(mock.state().catalog_requests, 1);
    // Fresh: no request at all.
    assert!(env.run(&["--help"]).status.success());
    assert_eq!(mock.state().catalog_requests, 1);
    // Old: asks with If-None-Match and gets 304.
    let path = env.cache().join("catalog.json");
    let mut cache = read_json(&path);
    cache["fetched_at"] = json!(0);
    std::fs::write(&path, cache.to_string()).unwrap();
    assert!(env.run(&["--help"]).status.success());
    assert_eq!(mock.state().catalog_requests, 2);
    assert_eq!(mock.state().not_modified, 1);
    mock.stop();
}

#[test]
fn an_expiring_token_is_refreshed_and_saved() {
    let mock = Mock::start(Options::default());
    let env = Env::new(&mock);
    env.sign_in("2000-01-01T00:00:00Z");
    let output = env.run(&["whoami"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.contains("홍길동") && out.contains("회장단") && out.contains("7기"),
        "{out}"
    );
    assert_eq!(mock.state().refreshes, 1);
    let creds = read_json(&env.credentials());
    assert_eq!(creds["access_token"], "access-1");
    assert_eq!(creds["refresh_token"], "refresh-1");

    // A refresh token the server no longer accepts: sign in again.
    env.sign_in("2000-01-01T00:00:00Z");
    let output = env.run(&["whoami", "--json"]);
    assert_eq!(output.status.code(), Some(3));
    let answer: Value = serde_json::from_str(stdout(&output).trim()).unwrap();
    assert!(answer["error"]["detail"]
        .as_str()
        .unwrap()
        .contains("aiku login"));
    mock.stop();
}

#[test]
fn writes_ask_first_and_run_with_yes() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let args = [
        "attendance",
        "set",
        "--session",
        "00000000-0000-4000-8000-00000000aaaa",
        "--member",
        "홍길동",
        "--status",
        "지각",
    ];
    let output = env.run(&args);
    assert_eq!(output.status.code(), Some(9));
    let err = stderr(&output);
    assert!(
        err.contains("보낼 내용") && err.contains("status   지각"),
        "{err}"
    );
    assert!(err.contains("--yes"), "{err}");
    assert!(
        mock.state().calls.is_empty(),
        "nothing is sent without a yes"
    );

    let mut with_yes = args.to_vec();
    with_yes.push("--yes");
    let output = env.run(&with_yes);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("updated"));
    assert_eq!(mock.state().calls.len(), 1);
    mock.stop();
}

#[test]
fn a_write_with_a_dry_run_shows_the_database_plan_first() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let args = [
        "points",
        "add",
        "--members",
        "이찬, 김용주",
        "--members",
        "박민수",
        "--points",
        "-1",
        "--title",
        "지각",
    ];

    // Not a terminal and no --yes: the plan, then a refusal; nothing is kept.
    let output = env.run(&args);
    assert_eq!(output.status.code(), Some(9), "{}", stderr(&output));
    let err = stderr(&output);
    assert!(err.contains("미리보기"), "{err}");
    assert!(err.contains("대상 3명"), "{err}");
    assert!(err.contains("이찬(7기), 김용주(7기), 박민수(7기)"), "{err}");
    assert!(
        err.contains("바뀔 행 4개 (point_event_members, point_events)"),
        "{err}"
    );
    assert!(err.contains("--yes"), "{err}");
    {
        let calls = &mock.state().calls;
        assert_eq!(calls.len(), 1, "only the dry run is sent");
        assert_eq!(
            calls[0].1,
            json!({ "members": ["이찬", "김용주", "박민수"], "points": -1.0, "title": "지각", "dry_run": true })
        );
    }

    // --yes: run once, for real, and say how to undo it.
    let mut with_yes = args.to_vec();
    with_yes.push("--yes");
    let output = env.run(&with_yes);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output)
            .contains("되돌리려면: aiku history undo --batch 00000000-0000-4000-8000-0000000bbbbb"),
        "{}",
        stdout(&output)
    );
    {
        let calls = &mock.state().calls;
        assert_eq!(calls.len(), 2);
        assert!(calls[1].1.get("dry_run").is_none(), "{:?}", calls[1].1);
    }

    // --dry-run: run once and print the plan; no question, no hint.
    let mut dry = args.to_vec();
    dry.push("--dry-run");
    let output = env.run(&dry);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("rows_changed"),
        "{}",
        stdout(&output)
    );
    assert!(!stdout(&output).contains("되돌리려면"));
    {
        let calls = &mock.state().calls;
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[2].1["dry_run"], json!(true));
    }
    mock.stop();
}

#[test]
fn logout_revokes_and_deletes_the_file() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let output = env.run(&["logout"]);
    assert!(output.status.success());
    assert!(stdout(&output).contains("로그아웃했습니다"));
    assert!(!env.credentials().exists());
    assert!(mock.state().revoked.contains(&"refresh-0".to_string()));
    let output = env.run(&["logout"]);
    assert!(stdout(&output).contains("로그인되어 있지 않습니다"));
    mock.stop();
}

#[test]
fn bare_aiku_outside_a_terminal_prints_help() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let output = env.run(&[]);
    assert!(output.status.success());
    assert!(stdout(&output).contains("사용법: aiku [옵션] [명령]"));
    let output = env.run(&["--version"]);
    assert_eq!(
        stdout(&output).trim(),
        format!("aiku {}", env!("CARGO_PKG_VERSION"))
    );
    let output = env.run(&["completions", "zsh"]);
    assert!(
        stdout(&output).contains("members"),
        "completions include the catalog"
    );
    mock.stop();
}
