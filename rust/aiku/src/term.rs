//! Printed output: colours, the logo, rendered results, errors and the yes/no question.
//! `anstream` drops the colours when output is not a terminal (or `NO_COLOR` is set) and
//! turns them on in the Windows console.

use std::io::{BufRead, IsTerminal, Write};

use anstyle::{Effects, Style};

use crate::colors::{self, anstyle_color, Depth, Rgb};
use crate::error::Failure;
use crate::render::{Line, Tone, NO_LIMIT};
use crate::{bigtext, logo};

pub fn depth() -> Depth {
    if std::io::stdout().is_terminal() {
        Depth::detect()
    } else {
        Depth::None
    }
}

pub fn stdout_is_tty() -> bool {
    std::io::stdout().is_terminal()
}

pub fn stdin_is_tty() -> bool {
    std::io::stdin().is_terminal()
}

/// The terminal's width, or no limit when output goes to a file or a pipe.
pub fn width() -> usize {
    if !stdout_is_tty() {
        return NO_LIMIT;
    }
    crossterm::terminal::size()
        .map(|(w, _)| usize::from(w))
        .unwrap_or(100)
}

pub fn fg(color: Rgb, depth: Depth) -> Style {
    Style::new().fg_color(anstyle_color(color, depth))
}

fn tone_style(tone: Tone, depth: Depth) -> Style {
    match tone {
        Tone::Plain => Style::new(),
        Tone::Key => fg(colors::GREEN, depth),
        Tone::Muted => fg(colors::MUTED, depth),
        Tone::Header => Style::new().effects(Effects::BOLD),
        Tone::Title => fg(colors::TEAL, depth).effects(Effects::BOLD),
    }
}

pub fn paint(text: &str, style: Style) -> String {
    format!("{}{text}{}", style.render(), style.render_reset())
}

pub fn print_lines(lines: &[Line]) {
    let depth = depth();
    let mut out = anstream::stdout();
    for line in lines {
        let text: String = line
            .iter()
            .map(|seg| paint(&seg.text, tone_style(seg.tone, depth)))
            .collect();
        let _ = writeln!(out, "{}", text.trim_end());
    }
}

/// Lines for stderr, coloured for stderr's terminal.
pub fn eprint_lines(lines: &[Line]) {
    let depth = if std::io::stderr().is_terminal() {
        Depth::detect()
    } else {
        Depth::None
    };
    let mut err = anstream::stderr();
    for line in lines {
        let text: String = line
            .iter()
            .map(|seg| paint(&seg.text, tone_style(seg.tone, depth)))
            .collect();
        let _ = writeln!(err, "{}", text.trim_end());
    }
}

/// The logo in the brand gradient, `cols` wide.
pub fn logo_lines(cols: u16, depth: Depth) -> Vec<String> {
    logo::render(cols)
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|cell| match cell.color {
                    Some(color) => paint(&cell.ch.to_string(), fg(color, depth)),
                    None => cell.ch.to_string(),
                })
                .collect()
        })
        .collect()
}

/// The sign-in code in large letters with the brand gradient, and plainly beneath.
pub fn big_code_lines(code: &str, depth: Depth) -> Vec<String> {
    let Some(rows) = bigtext::render(code) else {
        return vec![paint(code, Style::new().effects(Effects::BOLD))];
    };
    let total = bigtext::width(code).max(1);
    rows.iter()
        .map(|row| {
            row.chars()
                .enumerate()
                .map(|(i, ch)| {
                    if ch == ' ' {
                        " ".to_string()
                    } else {
                        let t = i as f32 / (total - 1).max(1) as f32;
                        paint(&ch.to_string(), fg(colors::gradient(t), depth))
                    }
                })
                .collect()
        })
        .collect()
}

/// `오류 OPS_FORBIDDEN` and the Korean detail, on stderr.
pub fn print_failure(failure: &Failure) {
    let depth = if std::io::stderr().is_terminal() {
        Depth::detect()
    } else {
        Depth::None
    };
    let mut err = anstream::stderr();
    let badge = paint(
        &format!(" {} ", failure.code),
        Style::new()
            .fg_color(anstyle_color(colors::WHITE, depth))
            .bg_color(anstyle_color(colors::RED, depth))
            .effects(Effects::BOLD),
    );
    let _ = writeln!(err, "{badge} {}", failure.detail);
}

/// Asks a yes/no question on stderr; anything but y/yes/예/네 is no.
pub fn confirm(question: &str) -> bool {
    let mut err = std::io::stderr();
    let _ = write!(err, "{question} [y/N] ");
    let _ = err.flush();
    let mut answer = String::new();
    if std::io::stdin().lock().read_line(&mut answer).is_err() {
        return false;
    }
    matches!(
        answer.trim().to_lowercase().as_str(),
        "y" | "yes" | "예" | "네" | "ㅛ"
    )
}
