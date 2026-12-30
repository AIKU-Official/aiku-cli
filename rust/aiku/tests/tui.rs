//! The command screen drawn into ratatui's TestBackend. The home screen is kept as a text
//! snapshot in tests/snapshots (rewrite it with UPDATE_SNAPSHOTS=1).

use std::sync::{Arc, Mutex};

use aiku::catalog::Catalog;
use aiku::colors::Depth;
use aiku::error::Failure;
use aiku::tui::{view, App, Executor, Theme};
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::backend::TestBackend;
use ratatui::Terminal;
use serde_json::{json, Value};
use unicode_width::UnicodeWidthStr;

const CATALOG: &str = include_str!("fixtures/catalog.json");

fn catalog() -> Catalog {
    Catalog::parse(serde_json::from_str(CATALOG).unwrap()).unwrap()
}

fn app(executor: Option<Executor>) -> App {
    let mut app = App::new(Some(catalog()), Theme::new(Depth::TrueColor), executor);
    // The snapshot is of aiku.kr, whatever AIKU_URL the shell has.
    app.base_label = None;
    app
}

/// The screen as text, one line a row; wide characters take their two cells once.
fn screen(app: &mut App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view::draw(frame, app)).unwrap();
    let buffer = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..height {
        let mut line = String::new();
        let mut skip = 0;
        for x in 0..width {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            let symbol = buffer[(x, y)].symbol();
            line.push_str(symbol);
            skip = symbol.width().saturating_sub(1);
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

fn key(app: &mut App, code: KeyCode) {
    app.on_key(KeyEvent::new(code, KeyModifiers::NONE));
}

#[test]
fn home_screen_snapshot() {
    let mut app = app(None);
    let text = screen(&mut app, 110, 36).replace(env!("CARGO_PKG_VERSION"), "X.Y.Z");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/snapshots/home.txt");
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() || !std::path::Path::new(path).exists() {
        std::fs::write(path, &text).unwrap();
    }
    let expected = std::fs::read_to_string(path).unwrap();
    assert_eq!(text, expected, "\n{text}");
    assert!(text.contains("AIKU  Command Line Interface"));
    assert!(text.contains("명령 22개 · 실행할 수 있는 명령 20개"));
    assert!(
        text.contains("● 홍길동  ·  7기  ·  시니어  ·  회장    회장단 권한"),
        "{text}"
    );
    // The command line is there and has the focus.
    assert!(text.contains("› 명령을 입력하세요"), "{text}");
}

fn settle(app: &mut App) {
    for _ in 0..100 {
        app.on_tick();
        if app.running.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

fn typed(app: &mut App, text: &str) {
    for ch in text.chars() {
        key(app, KeyCode::Char(ch));
    }
}

#[test]
fn the_command_line_completes_and_runs() {
    let executor: Executor = Arc::new(|name: &str, args: &Value| {
        assert_eq!(name, "members.find");
        assert_eq!(args, &json!({ "query": "홍 길" }));
        Ok(json!([{ "name": "홍길동", "generation": "7기" }]))
    });
    let mut app = app(Some(executor));
    typed(&mut app, "mem");
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("members  명령 3개"), "{text}");
    // Tab takes the completion; the next word is offered.
    key(&mut app, KeyCode::Tab);
    assert_eq!(app.prompt.text, "members ");
    typed(&mut app, "fi");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.prompt.text, "members find ");
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("--query"), "{text}");
    typed(&mut app, "--query \"홍 길\"");
    key(&mut app, KeyCode::Enter);
    settle(&mut app);
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("결과 · members find"), "{text}");
    assert!(text.contains("홍길동  7기"), "{text}");
    // The command line keeps the focus, and ↑ brings the line back.
    assert_eq!(app.focus, aiku::tui::app::Focus::Prompt);
    key(&mut app, KeyCode::Up);
    assert_eq!(app.prompt.text, "members find --query \"홍 길\"");
}

#[test]
fn the_command_line_reads_like_the_shell() {
    let mut app = app(None);
    // A leading aiku is fine; a missing required flag opens the form, marked.
    app.type_line("aiku members find");
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("╭ 실행"), "{text}");
    assert!(text.contains("필수 인자입니다"), "{text}");
    // A write asks first, as in the shell.
    let mut app = self::app(None);
    app.type_line("attendance set --session 00000000-0000-4000-8000-00000000aaaa --member 홍길동 --status late");
    assert!(app.confirm.is_some());
    // An area alone asks for one more word and keeps the line.
    let mut app = self::app(None);
    app.type_line("members");
    assert_eq!(app.prompt.text, "members ");
    // Unknown words say so and keep the line to fix.
    app.prompt.clear();
    app.type_line("membrs find");
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("존재하지 않는 명령입니다"), "{text}");
    assert_eq!(app.prompt.text, "membrs find");
    // The line's own words.
    app.type_line("quit");
    assert_eq!(app.exit, Some(aiku::tui::Exit::Quit));
}

#[test]
fn search_filters_the_menu() {
    let mut app = app(None);
    app.set_search("활동 점수");
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("summary"), "{text}");
    assert!(!text.contains("roster"), "{text}");
}

#[test]
fn the_form_runs_a_read_and_shows_the_result() {
    let executor: Executor = Arc::new(|name: &str, args: &Value| {
        assert_eq!(name, "members.find");
        assert_eq!(args, &json!({ "query": "홍" }));
        Ok(json!([{ "name": "홍길동", "generation": "7기" }]))
    });
    let mut app = app(Some(executor));
    assert!(app.open("members.find"));
    // Running with the required field empty marks it instead.
    key(&mut app, KeyCode::F(5));
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("필수 인자입니다"), "{text}");
    app.fill("query", "홍");
    key(&mut app, KeyCode::F(5));
    for _ in 0..100 {
        app.on_tick();
        if app.running.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("결과 · members find"), "{text}");
    assert!(text.contains("홍길동  7기"), "{text}");
    // Esc goes back to the form with its value kept, and again to the menu.
    key(&mut app, KeyCode::Esc);
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("╭ 실행"), "{text}");
    assert!(text.contains("› 홍"), "{text}");
    key(&mut app, KeyCode::Esc);
    key(&mut app, KeyCode::Char('q'));
    assert_eq!(app.exit, Some(aiku::tui::Exit::Quit));
}

#[test]
fn an_operation_without_arguments_runs_and_shows_an_empty_list() {
    let mut app = app(Some(Arc::new(|name, args| {
        assert_eq!((name, args), ("todo.list", &json!({})));
        Ok(json!({ "count": 0, "items": [] }))
    })));
    assert!(app.open("todo.list"));
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("aiku todo list"), "{text}");
    key(&mut app, KeyCode::F(5));
    settle(&mut app);
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("count  0"), "{text}");
    assert!(text.contains("items  (없음)"), "{text}");
}

#[test]
fn a_write_asks_for_confirmation() {
    let mut app = app(None);
    assert!(app.open("attendance.set"));
    app.fill("session", "00000000-0000-4000-8000-00000000aaaa");
    app.fill("member", "홍길동");
    app.fill("status", "late");
    key(&mut app, KeyCode::F(5));
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("실행하시겠습니까?"), "{text}");
    assert!(text.contains("status   late"), "{text}");
    key(&mut app, KeyCode::Char('n'));
    assert!(app.confirm.is_none());
}

#[test]
fn a_write_that_cannot_be_undone_says_so_before_it_runs() {
    let mut app = app(Some(Arc::new(|name, args| {
        assert_eq!((name, args), ("history.clear", &json!({ "dry_run": true })));
        Ok(json!({ "count": 42, "dry_run": true }))
    })));
    assert!(app.open("history.clear"));
    key(&mut app, KeyCode::F(5));
    settle(&mut app);
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("실행하시겠습니까?"), "{text}");
    assert!(text.contains("실행하면 되돌릴 수 없습니다."), "{text}");
    assert!(text.contains("count  42"), "{text}");
    key(&mut app, KeyCode::Char('n'));
    assert!(app.confirm.is_none() && app.running.is_none());
}

type Calls = Arc<Mutex<Vec<Value>>>;

/// An executor that answers with `answer` and keeps the arguments of every call.
fn recorder(answer: fn(&Value) -> Result<Value, Failure>) -> (Executor, Calls) {
    let calls = Calls::default();
    let kept = calls.clone();
    let executor: Executor = Arc::new(move |_: &str, args: &Value| {
        kept.lock().unwrap().push(args.clone());
        answer(args)
    });
    (executor, calls)
}

const POINTS_ADD: &str = "points add --members 홍길동,김철수 --points -1 --title 지각";

/// What the database answers to `POINTS_ADD`, dry run or not.
fn points_added(args: &Value) -> Result<Value, Failure> {
    Ok(json!({
        "title": args["title"],
        "members": [
            { "id": "m-1", "name": "홍길동", "generation": "7기" },
            { "id": "m-2", "name": "김철수", "generation": "8기" }
        ],
        "rows_changed": 3, "tables": ["point_events"],
        "warnings": ["김철수(8기)은 같은 사유로 이미 감점되었습니다."],
        "dry_run": args["dry_run"] == json!(true)
    }))
}

#[test]
fn a_write_shows_the_database_plan_and_only_y_runs_it() {
    let (executor, calls) = recorder(points_added);
    let mut app = app(Some(executor));
    app.type_line(POINTS_ADD);
    settle(&mut app);
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("실행하시겠습니까?"), "{text}");
    assert!(text.contains("미리보기 (저장되지 않음)"), "{text}");
    assert!(text.contains("홍길동(7기), 김철수(8기)"), "{text}");
    assert!(text.contains("변경 행 3개 (point_events)"), "{text}");
    let at = |part: &str| text.find(part).unwrap_or_else(|| panic!("{part}: {text}"));
    assert!(at("이미 감점되었습니다") < at("대상 2명"), "{text}");

    // Enter asked for the write, so it does not answer; nor does a key held down.
    key(&mut app, KeyCode::Enter);
    app.on_key(KeyEvent::new_with_kind(
        KeyCode::Char('y'),
        KeyModifiers::NONE,
        KeyEventKind::Repeat,
    ));
    assert!(app.confirm.is_some() && app.running.is_none());
    assert_eq!(calls.lock().unwrap().len(), 1, "only the dry run is sent");

    key(&mut app, KeyCode::Char('y'));
    settle(&mut app);
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("결과 · points add"), "{text}");
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0]["dry_run"], json!(true));
    assert!(calls[1].get("dry_run").is_none(), "{:?}", calls[1]);
    assert_eq!(calls[0]["members"], calls[1]["members"]);
}

#[test]
fn no_question_for_a_line_with_yes_or_dry_run() {
    let (executor, calls) = recorder(points_added);
    let mut app = app(Some(executor));
    for option in ["--yes", "--dry-run"] {
        app.type_line(&format!("{POINTS_ADD} {option}"));
        settle(&mut app);
        assert!(app.confirm.is_none(), "{option}");
        assert!(app.result.is_some(), "{option}");
    }
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert!(calls[0].get("dry_run").is_none(), "{:?}", calls[0]);
    assert_eq!(calls[1]["dry_run"], json!(true));
}

#[test]
fn a_refused_dry_run_is_shown_and_nothing_is_asked() {
    let (executor, calls) = recorder(|_| {
        let detail = "해당하는 회원이 없습니다.";
        Err(Failure::new("OPS_NOT_FOUND", detail))
    });
    let mut app = app(Some(executor));
    app.type_line(POINTS_ADD);
    settle(&mut app);
    assert!(app.confirm.is_none());
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("OPS_NOT_FOUND"), "{text}");
    assert!(text.contains("해당하는 회원이 없습니다."), "{text}");
    assert_eq!(calls.lock().unwrap().len(), 1);
}

#[test]
fn a_write_without_an_answer_says_that_it_may_be_saved() {
    let (executor, _) = recorder(|args| match args.get("dry_run") {
        Some(_) => points_added(args),
        None => Err(Failure::unanswered("operation timed out")),
    });
    let mut app = app(Some(executor));
    app.type_line(POINTS_ADD);
    settle(&mut app);
    key(&mut app, KeyCode::Char('y'));
    settle(&mut app);
    let result = app.result.as_ref().unwrap();
    let failure = result.outcome.as_ref().unwrap_err();
    assert_eq!(failure.code, "CLI_UNANSWERED");
    assert!(failure.detail.contains("이미 저장되었을 수 있습니다"));
}

#[test]
fn a_long_plan_scrolls_and_its_answer_line_stays() {
    let (executor, _) = recorder(|_| {
        let members: Vec<Value> = (1..=40)
            .map(|n| json!({ "name": format!("회원{n:02}"), "deleted": { "attendance": n } }))
            .collect();
        Ok(json!({ "members": members }))
    });
    let mut app = app(Some(executor));
    app.type_line(POINTS_ADD);
    settle(&mut app);
    let text = screen(&mut app, 110, 30);
    assert!(text.contains("대상 40명"), "{text}");
    assert!(text.contains("회원01  deleted (attendance 1)"), "{text}");
    assert!(!text.contains("회원40"), "{text}");
    assert!(text.contains("y  실행   n 취소   ↑↓ 스크롤"), "{text}");
    for _ in 0..9 {
        key(&mut app, KeyCode::PageDown);
    }
    let text = screen(&mut app, 110, 30);
    assert!(text.contains("회원40  deleted (attendance 40)"), "{text}");
    assert!(!text.contains("회원01"), "{text}");
    assert!(text.contains("y  실행   n 취소   ↑↓ 스크롤"), "{text}");
    assert!(app.confirm.is_some());
}

#[test]
fn two_quotes_in_the_form_are_an_empty_value() {
    let mut app = app(None);
    // A line with an option missing opens the form with what it gave.
    app.type_line("attendance set --member 홍길동 --note \"\"");
    let note = app.form().unwrap().values.last().unwrap();
    assert_eq!(note, "\"\"");
    app.fill("session", "00000000-0000-4000-8000-00000000aaaa");
    app.fill("status", "late");
    key(&mut app, KeyCode::F(5));
    let confirm = app.confirm.as_ref().unwrap();
    assert_eq!(confirm.args["note"], json!(""));
}

#[test]
fn forbidden_operations_do_not_open() {
    let mut app = app(None);
    assert!(!app.open("history.list"));
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("권한 없음: 현재 권한 단계로"), "{text}");
}

#[test]
fn errors_show_their_code() {
    let mut app = app(None);
    app.open("members.find");
    app.finish(
        1,
        json!({}),
        Err(aiku::error::Failure::new(
            "OPS_FORBIDDEN",
            "이 연산을 할 권한이 없습니다.",
        )),
    );
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("OPS_FORBIDDEN"), "{text}");
    assert!(text.contains("이 연산을 할 권한이 없습니다."), "{text}");
}

#[test]
fn small_terminals_degrade() {
    let mut app = app(None);
    // Narrow: one pane, a one-line header.
    let text = screen(&mut app, 60, 20);
    assert!(
        text.lines()
            .next()
            .unwrap()
            .contains("AIKU  Command Line Interface"),
        "{text}"
    );
    assert!(!text.contains("╭ 설명"), "{text}");
    // Too small: a request to make it larger.
    let text = screen(&mut app, 30, 8);
    assert!(text.contains("창이 너무 작습니다"), "{text}");
}

#[test]
fn signed_out_screen_offers_login() {
    let mut app = App::new(None, Theme::new(Depth::Ansi256), None);
    let text = screen(&mut app, 100, 30);
    assert!(text.contains("로그인이 필요합니다"), "{text}");
    assert!(text.contains("로그인 안 됨"), "{text}");
    key(&mut app, KeyCode::Enter);
    assert_eq!(app.exit, Some(aiku::tui::Exit::Login));
}

#[test]
fn operations_that_upload_files_point_to_the_terminal() {
    let executor: Executor = Arc::new(|name: &str, _: &Value| {
        panic!("{name} must not run from the screen");
    });
    let mut app = app(Some(executor));
    // The form does not open; the detail says where to run it.
    assert!(!app.open("talks.files_add"));
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("파일 업로드 연산은 이 화면에서"), "{text}");
    assert!(text.contains("file[] 필수"), "{text}");
    // Nor does the command line run it, with or without --yes; the line is kept.
    let line = "talks files-add --talk 00000000-0000-4000-8000-0000000000aa --files a.pdf --yes";
    app.type_line(line);
    assert!(app.confirm.is_none() && app.running.is_none());
    assert_eq!(app.prompt.text, line);
    let (status, error) = app.status.clone().unwrap();
    assert!(error && status.contains("aiku talks files-add"), "{status}");
}
