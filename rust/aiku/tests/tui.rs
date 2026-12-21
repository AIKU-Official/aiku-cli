//! The command screen drawn into ratatui's TestBackend. The home screen is kept as a text
//! snapshot in tests/snapshots (rewrite it with UPDATE_SNAPSHOTS=1).

use std::sync::Arc;

use aiku::catalog::Catalog;
use aiku::colors::Depth;
use aiku::tui::{view, App, Executor, Theme};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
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
    assert!(text.contains("명령 13개 · 실행할 수 있는 명령 11개"));
    assert!(text.contains("권한 없음"));
    assert!(text.contains("홍길동 7기  회장단"));
}

#[test]
fn search_filters_the_menu() {
    let mut app = app(None);
    app.set_search("상벌점");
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
    assert!(text.contains("꼭 넣어야 하는 값입니다"), "{text}");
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
fn a_write_asks_for_confirmation() {
    let mut app = app(None);
    assert!(app.open("attendance.set"));
    app.fill("session", "00000000-0000-4000-8000-00000000aaaa");
    app.fill("member", "홍길동");
    app.fill("status", "지각");
    key(&mut app, KeyCode::F(5));
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("실행할까요?"), "{text}");
    assert!(text.contains("status   지각"), "{text}");
    key(&mut app, KeyCode::Char('n'));
    assert!(app.confirm.is_none());
}

#[test]
fn forbidden_operations_do_not_open() {
    let mut app = app(None);
    assert!(!app.open("history.list"));
    let text = screen(&mut app, 110, 36);
    assert!(text.contains("권한 없음: 지금 권한 단계로는"), "{text}");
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
