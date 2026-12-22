//! Draws the README's pictures as SVG, from the real command screen and the real logo:
//!
//! ```sh
//! cargo run --example screens -- tui ../docs                # home.svg, complete.svg, result.svg
//! cargo run --example screens -- banner "제목" "aiku" "한 줄 소개" > ../docs/banner.svg
//! script -q /dev/null aiku … | cargo run --example screens -- shell "제목" > shell.svg
//! ```
//!
//! `tui` takes the commands from the catalog `aiku` last fetched from aiku.kr, with a made-up
//! member and made-up answers. Letters are placed cell by cell and blocks and frames are drawn
//! as shapes, so the pictures keep their grid with whatever fonts the reader has.

use std::fmt::Write as _;
use std::io::Read as _;
use std::sync::Arc;

use aiku::catalog::Catalog;
use aiku::colors::{self, gradient, Depth, Rgb};
use aiku::tui::{view, App, Executor, Theme};
use aiku::{logo, paths};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::backend::TestBackend;
use ratatui::style::{Color, Modifier};
use ratatui::Terminal;
use serde_json::{json, Value};
use unicode_width::UnicodeWidthChar;

const CELL_W: f32 = 9.0;
const CELL_H: f32 = 18.0;
const PAD: f32 = 20.0;
const BAR: f32 = 38.0;
const BACKGROUND: Rgb = Rgb(0x16, 0x18, 0x18);
const TEXT: Rgb = Rgb(0xe8, 0xe8, 0xe8);
const FONT: &str = "ui-monospace,'SF Mono',Menlo,Consolas,'D2Coding','Apple SD Gothic Neo','Malgun Gothic','Noto Sans KR',monospace";

#[derive(Clone, Copy, PartialEq)]
struct Cell {
    ch: char,
    fg: Rgb,
    bg: Option<Rgb>,
    bold: bool,
}

const BLANK: Cell = Cell {
    ch: ' ',
    fg: TEXT,
    bg: None,
    bold: false,
};

type Grid = Vec<Vec<Cell>>;

fn hex(Rgb(r, g, b): Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Which quarters of the cell a block character fills: upper left, upper right, lower left,
/// lower right.
fn quarters(ch: char) -> Option<[bool; 4]> {
    let order = " ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█";
    let bits = order.chars().position(|c| c == ch).filter(|i| *i > 0)?;
    Some([0, 1, 2, 3].map(|bit| bits & (1 << bit) != 0))
}

/// A frame character as a path from the cell's middle to its sides.
fn frame_path(ch: char, x: f32, y: f32) -> Option<String> {
    let (cx, cy) = (x + CELL_W / 2.0, y + CELL_H / 2.0);
    let (right, bottom) = (x + CELL_W, y + CELL_H);
    Some(match ch {
        '─' => format!("M{x} {cy}H{right}"),
        '│' => format!("M{cx} {y}V{bottom}"),
        '╭' => format!("M{cx} {bottom}Q{cx} {cy} {right} {cy}"),
        '╮' => format!("M{x} {cy}Q{cx} {cy} {cx} {bottom}"),
        '╰' => format!("M{cx} {y}Q{cx} {cy} {right} {cy}"),
        '╯' => format!("M{x} {cy}Q{cx} {cy} {cx} {y}"),
        _ => return None,
    })
}

fn wide(ch: char) -> bool {
    ch.width() == Some(2)
}

fn escape(ch: char) -> String {
    match ch {
        '&' => "&amp;".into(),
        '<' => "&lt;".into(),
        '>' => "&gt;".into(),
        _ => ch.to_string(),
    }
}

/// The cells as SVG, the first one at (`left`, `top`).
fn draw(grid: &Grid, left: f32, top: f32) -> String {
    let mut out = String::new();
    for (row, line) in grid.iter().enumerate() {
        let y = top + row as f32 * CELL_H;
        let x_of = |col: usize| left + col as f32 * CELL_W;
        let mut col = 0;
        while col < line.len() {
            let Some(bg) = line[col].bg else {
                col += 1;
                continue;
            };
            let start = col;
            while col < line.len() && line[col].bg == Some(bg) {
                col += 1;
            }
            let width = (col - start) as f32 * CELL_W;
            let _ = write!(
                out,
                r#"<rect x="{}" y="{y}" width="{width}" height="{CELL_H}" fill="{}"/>"#,
                x_of(start),
                hex(bg)
            );
        }
        let mut col = 0;
        while col < line.len() {
            let cell = line[col];
            let x = x_of(col);
            if cell.ch == ' ' || cell.ch == '\0' {
                col += 1;
            } else if let Some(filled) = quarters(cell.ch) {
                let (w, h) = (CELL_W / 2.0, CELL_H / 2.0);
                let mut path = String::new();
                for (i, _) in filled.iter().enumerate().filter(|(_, on)| **on) {
                    let (px, py) = (x + (i % 2) as f32 * w, y + (i / 2) as f32 * h);
                    let _ = write!(path, "M{px} {py}h{w}v{h}h-{w}z");
                }
                let _ = write!(
                    out,
                    r#"<path d="{path}" fill="{}" shape-rendering="crispEdges"/>"#,
                    hex(cell.fg)
                );
                col += 1;
            } else if frame_path(cell.ch, x, y).is_some() {
                let mut path = String::new();
                while let Some(next) = line.get(col).filter(|c| c.fg == cell.fg) {
                    let Some(step) = frame_path(next.ch, x_of(col), y) else {
                        break;
                    };
                    path.push_str(&step);
                    col += 1;
                }
                let _ = write!(
                    out,
                    r#"<path d="{path}" fill="none" stroke="{}"/>"#,
                    hex(cell.fg)
                );
            } else {
                // A run of letters in one style, each with its own x.
                let (mut xs, mut text) = (Vec::new(), String::new());
                while let Some(next) = line.get(col) {
                    let same = next.fg == cell.fg && next.bold == cell.bold;
                    let letter = quarters(next.ch).is_none()
                        && frame_path(next.ch, 0.0, 0.0).is_none()
                        && next.ch != ' ';
                    if next.ch == '\0' {
                        col += 1;
                        continue;
                    }
                    if !same || !letter || wide(next.ch) != wide(cell.ch) {
                        break;
                    }
                    xs.push((x_of(col) + if wide(cell.ch) { 0.6 } else { 0.0 }).to_string());
                    text.push_str(&escape(next.ch));
                    col += 1;
                }
                let mut look = String::new();
                if cell.bold {
                    look.push_str(r#" font-weight="700""#);
                }
                if wide(cell.ch) {
                    // Hangul fills its two cells, as in a terminal, rather than standing apart.
                    look.push_str(r#" font-size="16.5""#);
                }
                let _ = write!(
                    out,
                    r#"<text x="{}" y="{}" fill="{}"{look}>{text}</text>"#,
                    xs.join(" "),
                    y + 13.5,
                    hex(cell.fg)
                );
            }
        }
        out.push('\n');
    }
    out
}

/// A terminal window around `body`, which is `cols` by `rows` cells.
fn window(title: &str, cols: usize, rows: usize, body: &str) -> String {
    let width = cols as f32 * CELL_W + PAD * 2.0;
    let height = rows as f32 * CELL_H + BAR + PAD * 1.6;
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img" aria-label="{title}" font-family="{FONT}" font-size="14.5" xml:space="preserve">
<style>
.wipe{{animation:wipe 1.1s cubic-bezier(.2,.7,.2,1) both}}
.blink{{animation:blink 1.1s steps(1) infinite}}
@keyframes wipe{{from{{clip-path:inset(0 100% 0 0)}}to{{clip-path:inset(0 0 0 0)}}}}
@keyframes blink{{50%{{opacity:0}}}}
@media (prefers-reduced-motion:reduce){{.wipe,.blink{{animation:none}}}}
</style>
<rect x=".5" y=".5" width="{}" height="{}" rx="13" fill="{}" stroke="#3a3f3e"/>
<path d="M1 {BAR}H{}" stroke="#2a2e2d"/>
"##,
        width - 1.0,
        height - 1.0,
        hex(BACKGROUND),
        width - 1.0,
    );
    for (i, color) in [colors::GREEN, colors::TEAL, colors::GREEN_LIGHT]
        .into_iter()
        .enumerate()
    {
        let _ = write!(
            out,
            r#"<circle cx="{}" cy="{}" r="5.5" fill="{}"/>"#,
            22.0 + i as f32 * 18.0,
            BAR / 2.0,
            hex(color)
        );
    }
    let _ = writeln!(
        out,
        r##"<text x="{}" y="{}" fill="#8c8c8c" font-size="13" text-anchor="middle">{title}</text>"##,
        width / 2.0,
        BAR / 2.0 + 4.5
    );
    out.push_str(body);
    out.push_str("</svg>\n");
    out
}

fn put(line: &mut Vec<Cell>, text: &str, style: impl Fn(usize) -> Cell) {
    for (i, ch) in text.chars().enumerate() {
        let cell = Cell { ch, ..style(i) };
        line.push(cell);
        if wide(ch) {
            line.push(Cell { ch: '\0', ..cell });
        }
    }
}

fn styled(fg: Rgb, bold: bool) -> impl Fn(usize) -> Cell {
    move |_| Cell { fg, bold, ..BLANK }
}

/// The logo after a prompt, then a line about the tool and a waiting cursor.
fn banner(title: &str, command: &str, about: &str) -> String {
    const COLS: usize = 92;
    const LOGO: u16 = 64;
    let mut prompt = Vec::new();
    put(&mut prompt, "› ", styled(colors::GREEN, true));
    put(&mut prompt, command, styled(TEXT, true));
    let logo: Grid = logo::render(LOGO)
        .into_iter()
        .map(|line| {
            line.into_iter()
                .map(|c| Cell {
                    ch: c.ch,
                    fg: c.color.unwrap_or(TEXT),
                    ..BLANK
                })
                .collect()
        })
        .collect();
    let mut line = Vec::new();
    put(&mut line, about, |_| BLANK);
    let count = line.len().max(2);
    for (i, cell) in line.iter_mut().enumerate() {
        cell.fg = gradient(i as f32 / (count - 1) as f32);
        cell.bold = true;
    }
    let mut last = Vec::new();
    put(&mut last, "›", styled(colors::GREEN, true));

    let top = BAR + PAD * 0.8;
    let at = |row: usize| top + row as f32 * CELL_H;
    let centre = |cols: usize| PAD + ((COLS - cols) / 2) as f32 * CELL_W;
    let rows = logo.len();
    let mut body = draw(&vec![prompt], PAD, at(0));
    let _ = write!(
        body,
        r#"<g class="wipe">{}</g>"#,
        draw(&logo, centre(LOGO as usize), at(2))
    );
    body.push_str(&draw(&vec![line], centre(count), at(rows + 3)));
    body.push_str(&draw(&vec![last], PAD, at(rows + 5)));
    let _ = writeln!(
        body,
        r#"<rect class="blink" x="{}" y="{}" width="{CELL_W}" height="{}" fill="{}"/>"#,
        PAD + 2.0 * CELL_W,
        at(rows + 5) + 1.0,
        CELL_H - 2.0,
        hex(TEXT)
    );
    window(title, COLS, rows + 6, &body)
}

fn xterm(index: u8) -> Rgb {
    match index {
        0..=15 => {
            const BASE: [Rgb; 16] = [
                Rgb(0x1d, 0x1d, 0x1d),
                colors::RED,
                colors::GREEN,
                colors::AMBER,
                colors::SKY,
                Rgb(0xb7, 0x94, 0xf4),
                colors::TEAL,
                TEXT,
                colors::MUTED,
                colors::RED,
                colors::GREEN,
                colors::AMBER,
                colors::SKY,
                Rgb(0xb7, 0x94, 0xf4),
                colors::TEAL,
                colors::WHITE,
            ];
            BASE[index as usize]
        }
        16..=231 => {
            let level = |n: u8| if n == 0 { 0 } else { 55 + n * 40 };
            let n = index - 16;
            Rgb(level(n / 36), level(n / 6 % 6), level(n % 6))
        }
        _ => Rgb(
            8 + (index - 232) * 10,
            8 + (index - 232) * 10,
            8 + (index - 232) * 10,
        ),
    }
}

fn sgr(style: &mut Cell, codes: &str) {
    let codes: Vec<u8> = codes.split(';').map(|c| c.parse().unwrap_or(0)).collect();
    let mut i = 0;
    while i < codes.len() {
        match codes[i] {
            0 => *style = BLANK,
            1 => style.bold = true,
            2 => style.fg = colors::MUTED,
            22 => style.bold = false,
            39 => style.fg = TEXT,
            49 => style.bg = None,
            code @ 30..=37 => style.fg = xterm(code - 30),
            code @ 90..=97 => style.fg = xterm(code - 82),
            code @ (38 | 48) => {
                let color = match codes.get(i + 1) {
                    Some(5) if codes.len() > i + 2 => {
                        i += 2;
                        xterm(codes[i])
                    }
                    Some(2) if codes.len() > i + 4 => {
                        i += 4;
                        Rgb(codes[i - 2], codes[i - 1], codes[i])
                    }
                    _ => TEXT,
                };
                if code == 38 {
                    style.fg = color;
                } else {
                    style.bg = Some(color);
                }
            }
            _ => {}
        }
        i += 1;
    }
}

/// What a command printed, colours and all.
fn shell(title: &str, output: &str) -> String {
    let mut grid: Grid = vec![Vec::new()];
    let mut style = BLANK;
    let mut chars = output.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\n' => grid.push(Vec::new()),
            '\u{1b}' if chars.peek() == Some(&'[') => {
                chars.next();
                let mut codes = String::new();
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() {
                        if c == 'm' {
                            sgr(&mut style, &codes);
                        }
                        break;
                    }
                    codes.push(c);
                }
            }
            c if c.is_control() => {}
            c => put(grid.last_mut().unwrap(), &c.to_string(), |_| style),
        }
    }
    while grid.last().is_some_and(Vec::is_empty) {
        grid.pop();
    }
    let cols = grid.iter().map(Vec::len).max().unwrap_or(0).max(60);
    window(title, cols, grid.len(), &draw(&grid, PAD, BAR + PAD * 0.8))
}

fn screen(app: &mut App, title: &str, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view::draw(frame, app)).unwrap();
    let buffer = terminal.backend().buffer();
    let color = |c: Color| match c {
        Color::Rgb(r, g, b) => Some(Rgb(r, g, b)),
        _ => None,
    };
    let mut grid: Grid = Vec::new();
    for y in 0..height {
        let mut line: Vec<Cell> = Vec::new();
        while line.len() < width as usize {
            let cell = &buffer[(line.len() as u16, y)];
            let style = Cell {
                ch: ' ',
                fg: color(cell.fg).unwrap_or(TEXT),
                bg: color(cell.bg),
                bold: cell.modifier.contains(Modifier::BOLD),
            };
            put(&mut line, cell.symbol(), |_| style);
        }
        grid.push(line);
    }
    // No version: the picture outlives a release.
    let version = format!(" · v{}", env!("CARGO_PKG_VERSION"));
    for line in &mut grid {
        let text: String = line.iter().map(|c| c.ch).collect();
        if let Some(at) = text.find(&version) {
            let from = text[..at].chars().count();
            line[from..from + version.chars().count()].fill(BLANK);
        }
    }
    window(
        title,
        width as usize,
        height as usize,
        &draw(&grid, PAD, BAR + PAD * 0.8),
    )
}

fn answers() -> Executor {
    Arc::new(|name: &str, _: &Value| {
        Ok(match name {
            "schedule.get" => json!({
                "kind": "seminar", "season": "27-1",
                "rows": [
                    { "number": 1, "date": "2027-03-04", "speakers": ["홍길동", "김철수"] },
                    { "number": 2, "date": "2027-03-11", "speakers": ["이영희", "박민수"] },
                    { "number": 3, "date": "2027-03-18", "speakers": ["최지우", "정하늘"] },
                    { "number": 4, "date": "2027-03-25", "speakers": ["강바다", "윤서준"] }
                ]
            }),
            _ => json!([]),
        })
    })
}

fn tui(dir: &str) {
    let file = paths::catalog_file().expect("a cache folder");
    let cached: Value = serde_json::from_str(
        &std::fs::read_to_string(file).expect("run aiku once, to fetch the catalog"),
    )
    .unwrap();
    let mut catalog = cached["catalog"].clone();
    catalog["actor"] = json!({
        "id": "00000000-0000-4000-8000-000000000001", "name": "홍길동", "generation": "7기",
        "level": "president", "grade": "senior", "gradeLabel": "시니어", "positions": ["회장"]
    });
    let app = || {
        let catalog = Catalog::parse(catalog.clone()).unwrap();
        let mut app = App::new(Some(catalog), Theme::new(Depth::TrueColor), Some(answers()));
        app.base_label = None;
        app
    };
    let typed = |app: &mut App, text: &str| {
        for ch in text.chars() {
            app.on_key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE));
        }
    };
    let save = |name: &str, svg: String| std::fs::write(format!("{dir}/{name}.svg"), svg).unwrap();

    save("home", screen(&mut app(), "aiku", 110, 34));

    let mut completing = app();
    typed(&mut completing, "points ");
    save("complete", screen(&mut completing, "aiku", 110, 34));

    let mut answered = app();
    answered.type_line("schedule get --kind 세미나 --season 27-1");
    for _ in 0..200 {
        answered.on_tick();
        if answered.running.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    save("result", screen(&mut answered, "aiku", 110, 34));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["tui", dir] => tui(dir),
        ["banner", title, command, about] => print!("{}", banner(title, command, about)),
        ["shell", title] => {
            let mut output = String::new();
            std::io::stdin().read_to_string(&mut output).unwrap();
            print!("{}", shell(title, &output));
        }
        _ => {
            eprintln!(
                "screens tui <dir> | banner <title> <command> <about> | shell <title> < output"
            );
            std::process::exit(2);
        }
    }
}
