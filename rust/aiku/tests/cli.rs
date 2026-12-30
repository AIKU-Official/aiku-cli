//! The `aiku` binary against the mock gateway: sign-in, commands, errors, cache, refresh.

mod support;

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};
use support::{Mock, Options, CATALOG};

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
            "member": { "id": "00000000-0000-4000-8000-000000000001", "name": "홍길동", "level": "presidency" }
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
    assert_eq!(creds["member"]["level"], "presidency");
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
    assert!(answer["error"]["detail"].as_str().unwrap().contains("거부"));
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
        stderr(&output).contains("필수 인자가 누락되었습니다: --query"),
        "{}",
        stderr(&output)
    );
    let output = env.run(&["members", "roster", "--grade", "freshman"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("junior, senior, active_ob, ob"),
        "{}",
        stderr(&output)
    );
    let output = env.run(&["members", "find", "--query", "a", "--generation", "여덟"]);
    assert!(
        stderr(&output).contains("정수여야 합니다"),
        "{}",
        stderr(&output)
    );
    let output = env.run(&["memers"]);
    assert!(
        stderr(&output).contains("유사한 이름: `members`"),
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
    assert!(!out.contains("access"), "forbidden areas are hidden: {out}");
    assert!(
        out.contains("권한이 없는 명령 2개는 표시하지 않습니다"),
        "{out}"
    );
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
    assert!(out.contains("aiku members find --query \"홍\""), "{out}");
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
    assert_eq!(
        mock.state().token_requests,
        2,
        "a refusal is not tried again"
    );
    mock.stop();
}

#[test]
fn a_refresh_the_server_could_not_answer_is_tried_once_more() {
    let mock = Mock::start(Options {
        failing_tokens: 1,
        ..Default::default()
    });
    let env = Env::new(&mock);
    env.sign_in("2000-01-01T00:00:00Z");
    let output = env.run(&["whoami"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(mock.state().token_requests, 2);
    assert_eq!(read_json(&env.credentials())["refresh_token"], "refresh-1");
    mock.stop();
}

#[test]
fn a_server_error_does_not_end_the_sign_in() {
    let mock = Mock::start(Options {
        failing_tokens: 2,
        ..Default::default()
    });
    let env = Env::new(&mock);
    env.sign_in("2000-01-01T00:00:00Z");
    let output = env.run(&["points", "me", "--json"]);
    assert_eq!(output.status.code(), Some(8), "{}", stdout(&output));
    let answer: Value = serde_json::from_str(stdout(&output).trim()).unwrap();
    assert_eq!(answer["error"]["code"], "CLI_NETWORK");
    let detail = answer["error"]["detail"].as_str().unwrap();
    assert!(
        detail.contains("일시적인 오류") && !detail.contains("aiku login"),
        "{detail}"
    );
    assert_eq!(
        read_json(&env.credentials())["refresh_token"],
        "refresh-0",
        "the saved sign-in is kept"
    );

    // The next command works with the same sign-in.
    let output = env.run(&["whoami"]);
    assert!(output.status.success(), "{}", stderr(&output));
    mock.stop();
}

#[test]
fn what_the_cached_catalog_lacks_is_looked_up_once() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    assert!(env.run(&["--help"]).status.success());
    // The cache holds an older catalog, in which members find had no --generation.
    let path = env.cache().join("catalog.json");
    let mut cache = read_json(&path);
    cache["etag"] = json!("\"catalog-v0\"");
    for op in cache["catalog"]["operations"].as_array_mut().unwrap() {
        if op["name"] == "members.find" {
            let properties = op["input"]["properties"].as_object_mut().unwrap();
            assert!(properties.remove("generation").is_some());
        }
    }
    std::fs::write(&path, cache.to_string()).unwrap();
    let output = env.run(&["members", "find", "--query", "홍", "--generation", "7"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(mock.state().catalog_requests, 2);

    // What the newest catalog does not have either is refused.
    let output = env.run(&["members", "find", "--query", "홍", "--nothing"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("--nothing"), "{}", stderr(&output));
    assert_eq!(mock.state().catalog_requests, 3);
    mock.stop();
}

#[test]
fn a_write_whose_answer_is_lost_says_that_it_may_be_saved() {
    let mock = Mock::start(Options {
        lost_answers: true,
        ..Default::default()
    });
    let env = Env::signed_in(&mock);
    let detail = |args: &[&str]| {
        let output = env.run(args);
        assert_eq!(output.status.code(), Some(8), "{}", stdout(&output));
        let answer: Value = serde_json::from_str(stdout(&output).trim()).unwrap();
        assert_eq!(answer["error"]["code"], "CLI_UNANSWERED");
        answer["error"]["detail"].as_str().unwrap().to_string()
    };
    let write = detail(&[
        "points",
        "add",
        "--members",
        "홍길동",
        "--points",
        "-1",
        "--title",
        "지각",
        "--yes",
        "--json",
    ]);
    assert!(write.contains("502"), "{write}");
    assert!(write.contains("이미 저장되었을 수 있습니다"), "{write}");
    assert!(write.contains("aiku history list"), "{write}");
    assert_eq!(mock.state().calls.len(), 1, "it is not sent again");

    // A read saves nothing, so there is nothing to look for.
    let read = detail(&["members", "find", "--query", "홍", "--json"]);
    assert!(!read.contains("저장"), "{read}");
    mock.stop();
}

#[test]
fn login_waits_through_a_server_error() {
    let mock = Mock::start(Options {
        pending_polls: 0,
        failing_tokens: 1,
        ..Default::default()
    });
    let env = Env::new(&mock);
    let output = env.run(&["login", "--no-browser"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(mock.state().token_requests, 2);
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
        "late",
    ];
    let output = env.run(&args);
    assert_eq!(output.status.code(), Some(9));
    let err = stderr(&output);
    assert!(
        err.contains("요청 인자") && err.contains("status   late"),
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
        "홍길동, 김철수",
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
    assert!(
        err.contains("홍길동(7기), 김철수(7기), 박민수(7기)"),
        "{err}"
    );
    assert!(
        err.contains("변경 행 4개 (point_event_members, point_events)"),
        "{err}"
    );
    assert!(err.contains("--yes"), "{err}");
    {
        let calls = &mock.state().calls;
        assert_eq!(calls.len(), 1, "only the dry run is sent");
        assert_eq!(
            calls[0].1,
            json!({ "members": ["홍길동", "김철수", "박민수"], "points": -1.0, "title": "지각", "dry_run": true })
        );
    }

    // --yes: run once, for real, and say how to undo it.
    let mut with_yes = args.to_vec();
    with_yes.push("--yes");
    let output = env.run(&with_yes);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output)
            .contains("되돌리기: aiku history undo --batch 00000000-0000-4000-8000-0000000bbbbb"),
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
    assert!(!stdout(&output).contains("되돌리기"));
    {
        let calls = &mock.state().calls;
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[2].1["dry_run"], json!(true));
    }
    mock.stop();
}

#[test]
fn points_reset_needs_a_season_and_shows_how_many_members_it_reaches() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let output = env.run(&["points", "reset"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("--through"), "{}", stderr(&output));

    let args = ["points", "reset", "--through", "26-2"];
    let output = env.run(&args);
    assert_eq!(output.status.code(), Some(9), "{}", stderr(&output));
    let err = stderr(&output);
    // No list of names here, only how many.
    let count = err
        .lines()
        .find(|line| line.trim_start().starts_with("count"));
    assert!(count.is_some_and(|line| line.contains("25")), "{err}");
    assert!(err.contains("변경 행 9개"), "{err}");
    assert_eq!(
        mock.state().calls,
        [(
            "points.reset".to_string(),
            json!({ "through": "26-2", "dry_run": true })
        )]
    );

    let output = env.run(&["points", "reset", "--through", "26-2", "--yes"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("되돌리기: aiku history undo --batch"),
        "{}",
        stdout(&output)
    );
    assert_eq!(mock.state().calls[1].1, json!({ "through": "26-2" }));
    mock.stop();
}

#[test]
fn history_clear_says_it_cannot_be_undone_and_gives_no_undo_hint() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let help = env.run(&["history", "clear", "--help"]);
    assert!(
        stdout(&help).contains("실행하면 되돌릴 수 없습니다."),
        "{}",
        stdout(&help)
    );

    // Not a terminal and no --yes: how much would go, then a refusal.
    let output = env.run(&["history", "clear"]);
    assert_eq!(output.status.code(), Some(9), "{}", stderr(&output));
    let err = stderr(&output);
    assert!(err.contains("미리보기"), "{err}");
    assert!(err.contains("실행하면 되돌릴 수 없습니다."), "{err}");
    for (key, value) in [("count", "42"), ("rows", "317")] {
        let line = err.lines().find(|line| line.trim_start().starts_with(key));
        assert!(line.is_some_and(|line| line.contains(value)), "{err}");
    }
    assert_eq!(
        mock.state().calls,
        [("history.clear".to_string(), json!({ "dry_run": true }))]
    );

    let output = env.run(&["history", "clear", "--yes"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        !stdout(&output).contains("history undo"),
        "{}",
        stdout(&output)
    );
    assert_eq!(mock.state().calls.len(), 2);
    assert_eq!(mock.state().calls[1].1, json!({}));
    mock.stop();
}

#[test]
fn a_member_reads_their_todo_and_calendar_address_without_arguments() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);

    let output = env.run(&["todo", "list"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("items 1건"), "{out}");
    assert!(out.contains("slides") && out.contains("세미나"), "{out}");

    let output = env.run(&["calendar", "link"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("https://aiku.kr/calendar/0a1b2c.ics"), "{out}");

    // Not a terminal and no --yes: what it would end, then a refusal.
    let output = env.run(&["calendar", "renew"]);
    assert_eq!(output.status.code(), Some(9), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("더 이상 갱신되지 않습니다"),
        "{}",
        stderr(&output)
    );
    let output = env.run(&["calendar", "renew", "--yes"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(
        out.contains("3d4e5f.ics") && !out.contains("history undo"),
        "{out}"
    );
    let calls: Vec<_> = mock.state().calls.iter().map(|c| c.1.clone()).collect();
    assert_eq!(
        calls,
        [json!({}), json!({}), json!({ "dry_run": true }), json!({})]
    );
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
fn logout_says_when_the_server_did_not_revoke_the_tokens() {
    let mock = Mock::start(Options {
        failing_revoke: true,
        ..Default::default()
    });
    let env = Env::signed_in(&mock);
    let output = env.run(&["logout"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("폐기는 확인되지 않았습니다"), "{out}");
    assert!(!env.credentials().exists());
    assert_eq!(mock.state().revoked, ["refresh-0", "access-0"]);
    mock.stop();
}

#[test]
fn bare_aiku_outside_a_terminal_prints_help() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let output = env.run(&[]);
    assert!(output.status.success());
    assert!(stdout(&output).contains("사용법: aiku [options] [command]"));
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

const TALK: &str = "00000000-0000-4000-8000-0000000000aa";

/// A file under the test's folder, its path as typed on the command line.
fn file(env: &Env, name: &str, bytes: &[u8]) -> String {
    let path = env.dir.path().join(name);
    std::fs::write(&path, bytes).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn files_go_to_the_bucket_after_the_preview_and_the_real_run_names_them() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let a_bytes: Vec<u8> = b"%PDF-1.7\n\xff\x00binary"
        .iter()
        .copied()
        .cycle()
        .take(70_000)
        .collect();
    let a = file(&env, "a.pdf", &a_bytes);
    let b = file(&env, "b final.pdf", b"%PDF-1.4 small");
    let args = ["talks", "files-add", "--talk", TALK, "--files", &a, &b];

    // Not a terminal and no --yes: the plan with the files, then a refusal; nothing is put.
    let output = env.run(&args);
    assert_eq!(output.status.code(), Some(9), "{}", stderr(&output));
    let err = stderr(&output);
    assert!(err.contains("미리보기"), "{err}");
    assert!(err.contains("업로드 파일 2개"), "{err}");
    assert!(err.contains("a.pdf  68 KB"), "{err}");
    assert!(err.contains("b final.pdf  14 B"), "{err}");
    assert!(
        !err.contains("X-Amz-Signature"),
        "no signed URL is shown: {err}"
    );
    {
        let s = mock.state();
        assert!(s.uploads.is_empty());
        assert_eq!(s.calls.len(), 1);
        assert_eq!(
            s.calls[0].1,
            json!({
                "talk": TALK,
                "files": [{ "name": "a.pdf", "bytes": 70_000 }, { "name": "b final.pdf", "bytes": 14 }],
                "dry_run": true
            })
        );
    }

    // --yes: dry run, both files to the bucket, then the real run with their paths.
    let mut with_yes = args.to_vec();
    with_yes.push("--yes");
    let output = env.run(&with_yes);
    assert!(output.status.success(), "{}", stderr(&output));
    let err = stderr(&output);
    assert!(err.contains("완료 1/2  a.pdf  68 KB"), "{err}");
    assert!(err.contains("완료 2/2  b final.pdf  14 B"), "{err}");
    assert!(err.contains("파일 2개를 업로드했습니다"), "{err}");
    assert!(
        stdout(&output)
            .contains("되돌리기: aiku history undo --batch 00000000-0000-4000-8000-0000000ccccc"),
        "{}",
        stdout(&output)
    );
    {
        let s = mock.state();
        assert_eq!(s.uploads.len(), 2);
        let key = format!("talks/{TALK}/1797000000000-0123456789abcdef-a.pdf");
        assert_eq!(s.uploads[0].key, key);
        assert_eq!(s.uploads[0].body, a_bytes, "the bytes arrive as they are");
        assert_eq!(
            s.uploads[0].content_type.as_deref(),
            Some("application/pdf")
        );
        assert_eq!(s.uploads[0].content_length.as_deref(), Some("70000"));
        assert_eq!(
            s.uploads[0].authorization, None,
            "no token goes to the bucket"
        );
        assert_eq!(s.uploads[1].body, b"%PDF-1.4 small");
        let calls = &s.calls;
        assert_eq!(
            calls.len(),
            3,
            "the earlier dry run, this dry run, the real run"
        );
        assert_eq!(calls[1].1["dry_run"], json!(true));
        let real = &calls[2].1;
        assert_eq!(real["dry_run"], json!(false));
        assert_eq!(
            real["files"][0],
            json!({ "name": "a.pdf", "bytes": 70_000, "path": key })
        );
        assert_eq!(
            real["files"][1]["path"],
            format!("talks/{TALK}/1797000000000-0123456789abcdef-b-final.pdf")
        );
    }

    // --dry-run: the plan only, without its URLs; nothing is put.
    let mut dry = args.to_vec();
    dry.extend(["--dry-run", "--json"]);
    let output = env.run(&dry);
    assert!(output.status.success(), "{}", stderr(&output));
    let answer: Value = serde_json::from_str(stdout(&output).trim()).unwrap();
    assert_eq!(answer["dry_run"], json!(true));
    assert_eq!(answer["uploads"][0]["name"], "a.pdf");
    assert!(answer["uploads"][0].get("url").is_none(), "{answer}");
    assert_eq!(mock.state().uploads.len(), 2);
    mock.stop();
}

#[test]
fn a_missing_file_stops_before_anything_is_sent() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let a = file(&env, "a.pdf", b"%PDF");
    let missing = env.dir.path().join("없는 파일.pdf");
    let missing = missing.to_string_lossy();
    let output = env.run(&[
        "talks",
        "files-add",
        "--talk",
        TALK,
        "--files",
        &a,
        "--files",
        &missing,
        "--yes",
    ]);
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(err.contains("CLI_LOCAL"), "{err}");
    assert!(
        err.contains("파일이 없습니다") && err.contains("없는 파일.pdf"),
        "{err}"
    );
    // A folder is no file either.
    let folder = env.dir.path().to_string_lossy().into_owned();
    let output = env.run(&[
        "talks",
        "files-add",
        "--talk",
        TALK,
        "--files",
        &folder,
        "--yes",
    ]);
    assert!(
        stderr(&output).contains("일반 파일이 아닙니다"),
        "{}",
        stderr(&output)
    );
    assert!(mock.state().calls.is_empty());
    assert!(mock.state().uploads.is_empty());
    mock.stop();
}

#[test]
fn a_failed_upload_names_the_file_and_saves_nothing() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let a = file(&env, "a.pdf", b"%PDF-1.7 a");
    let broken = file(&env, "broken.pdf", b"%PDF-1.7 b");
    let output = env.run(&[
        "talks",
        "files-add",
        "--talk",
        TALK,
        "--files",
        &a,
        &broken,
        "--yes",
    ]);
    assert_eq!(output.status.code(), Some(8), "{}", stderr(&output));
    let err = stderr(&output);
    assert!(err.contains("CLI_UPLOAD"), "{err}");
    assert!(
        err.contains("파일을 업로드하지 못했습니다: broken.pdf (HTTP 403)"),
        "{err}"
    );
    assert!(err.contains("저장하지 않았습니다"), "{err}");
    let s = mock.state();
    assert_eq!(s.uploads.len(), 1, "the file before it went up");
    assert_eq!(s.calls.len(), 1, "only the dry run; no real run");
    drop(s);
    mock.stop();
}

#[test]
fn project_files_take_one_presentation_none_to_clear_and_many_pictures() {
    let mock = Mock::start(Options::default());
    let env = Env::signed_in(&mock);
    let project = "00000000-0000-4000-8000-0000000000bb";
    let output = env.run(&["projects", "files-set", "--help"]);
    let out = stdout(&output);
    assert!(out.contains("--presentation <file>"), "{out}");
    assert!(
        out.contains("none을 지정하면 기존 파일을 제거합니다"),
        "{out}"
    );
    assert!(out.contains("--images-add <file[]>"), "{out}");

    let photo = file(&env, "photo.png", &[0x89, b'P', b'N', b'G', 0, 1, 2]);
    let output = env.run(&[
        "projects",
        "files-set",
        "--project",
        project,
        "--presentation",
        "none",
        "--images-add",
        &photo,
        "--yes",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    {
        let s = mock.state();
        assert_eq!(
            s.calls[0].1,
            json!({
                "project": project, "presentation": null,
                "images_add": [{ "name": "photo.png", "bytes": 7 }], "dry_run": true
            })
        );
        assert_eq!(s.uploads[0].content_type.as_deref(), Some("image/png"));
        assert_eq!(s.calls[1].1["presentation"], Value::Null);
        assert!(s.calls[1].1["images_add"][0]["path"]
            .as_str()
            .unwrap()
            .starts_with(&format!("projects/{project}/")));
    }

    let slides = file(&env, "slides.pdf", b"%PDF-1.7 slides");
    let output = env.run(&[
        "projects",
        "files-set",
        "--project",
        project,
        "--presentation",
        &slides,
        "--yes",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let s = mock.state();
    let real = &s.calls.last().unwrap().1;
    assert_eq!(real["presentation"]["name"], "slides.pdf");
    assert_eq!(real["presentation"]["bytes"], 15);
    assert!(real["presentation"]["path"]
        .as_str()
        .unwrap()
        .ends_with("-slides.pdf"));
    drop(s);
    mock.stop();
}

#[test]
fn every_example_is_a_command_that_parses() {
    let catalog = aiku::catalog::Catalog::parse(serde_json::from_str(CATALOG).unwrap()).unwrap();
    for op in &catalog.operations {
        for example in &op.examples {
            let words = aiku::tui::prompt::split(example).unwrap();
            let matches = aiku::cli::build(Some(&catalog))
                .try_get_matches_from(&words)
                .unwrap_or_else(|err| panic!("{example}: {err}"));
            let (command, leaf) = aiku::cli::command_path(&matches);
            assert_eq!(command, op.command, "{example}");
            aiku::cli::args_from(leaf, op).unwrap();
        }
    }
}
