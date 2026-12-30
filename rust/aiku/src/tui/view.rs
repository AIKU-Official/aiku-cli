//! Drawing the TUI: header with the logo and who is signed in, the command menu, the
//! pane (details, form or result), the command line with its completions, the
//! confirmation of a write and the status bar.

use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, List, ListItem, Padding, Paragraph, Wrap};
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::catalog::{level_label, risk_label, Operation, HIGH_RISK_NOTE};
use crate::colors::{self, gradient};
use crate::render::{self, fit, wrap, Seg};
use crate::schema::Kind;
use crate::{cli, logo};

use super::app::{App, Focus, Pane, Row};
use super::prompt::SuggestionKind;
use super::theme::Theme;

/// What the header calls the tool, after the AIKU wordmark.
const TOOL_NAME: &str = "Command Line Interface";

/// Below this the screen asks to be made larger.
pub const MIN_WIDTH: u16 = 40;
pub const MIN_HEIGHT: u16 = 12;
/// From this width the menu and the pane sit side by side.
const TWO_PANES: u16 = 80;
/// The widest the question before a write gets.
const CONFIRM_WIDTH: u16 = 96;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let text = vec![
            Line::styled("창이 너무 작습니다", app.theme.bold()),
            Line::styled(
                format!("{MIN_WIDTH}×{MIN_HEIGHT} 이상이어야 합니다"),
                app.theme.muted(),
            ),
        ];
        let y = area.height.saturating_sub(2) / 2;
        let rect = Rect::new(area.x, area.y + y, area.width, 2.min(area.height));
        frame.render_widget(Paragraph::new(text).alignment(Alignment::Center), rect);
        return;
    }

    // The logo reads well from five rows up; below that the header is one line.
    let logo_rows = if area.height >= 34 && area.width >= 90 {
        6
    } else if area.height >= 26 && area.width >= 64 {
        5
    } else {
        0
    };
    let header_height = if logo_rows > 0 { logo_rows + 2 } else { 1 };
    let prompt_height = if app.signed_in() { 3 } else { 0 };
    let [header, rule, body, line, status] = Layout::vertical([
        Constraint::Length(header_height),
        Constraint::Length(1),
        Constraint::Min(4),
        Constraint::Length(prompt_height),
        Constraint::Length(1),
    ])
    .areas(area);

    draw_header(frame, app, header, logo_rows);
    draw_rule(frame, &app.theme, rule);
    if app.signed_in() {
        draw_body(frame, app, body);
        draw_prompt(frame, app, line);
    } else {
        draw_sign_in(frame, app, body);
    }
    // With the logo the header names who is signed in; otherwise the status bar does.
    draw_status(frame, app, status, logo_rows == 0);
    if app.confirm.is_some() {
        draw_confirm(frame, app, body);
    } else if app.signed_in() {
        draw_completions(frame, app, body, line);
    }
}

fn logo_lines(theme: &Theme, rows: u16) -> Vec<Line<'static>> {
    logo::render(logo::cols_for(rows))
        .into_iter()
        .map(|row| {
            Line::from(
                row.into_iter()
                    .map(|cell| match cell.color {
                        Some(color) => {
                            Span::styled(cell.ch.to_string(), Style::new().fg(theme.color(color)))
                        }
                        None => Span::raw(" "),
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}

/// Text with the brand gradient across its characters.
fn gradient_text(theme: &Theme, text: &str, modifier: Modifier) -> Vec<Span<'static>> {
    let n = text.chars().count().max(2) - 1;
    text.chars()
        .enumerate()
        .map(|(i, ch)| {
            Span::styled(
                ch.to_string(),
                Style::new()
                    .fg(theme.color(gradient(i as f32 / n as f32)))
                    .add_modifier(modifier),
            )
        })
        .collect()
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect, logo_rows: u16) {
    let theme = &app.theme;
    let version = env!("CARGO_PKG_VERSION");
    let place = app.base_label.clone().unwrap_or_else(|| "aiku.kr".into());
    let counts = match &app.catalog {
        Some(catalog) => format!(
            "명령 {}개 · 실행할 수 있는 명령 {}개",
            catalog.operations.len(),
            catalog.allowed_count()
        ),
        None => "로그인이 필요합니다".into(),
    };
    if logo_rows == 0 {
        let mut spans = vec![Span::raw(" ")];
        spans.extend(gradient_text(theme, "AIKU", Modifier::BOLD));
        spans.push(Span::styled(format!("  {TOOL_NAME}"), theme.bold()));
        spans.push(Span::styled(
            format!("  {place} · v{version}"),
            theme.muted(),
        ));
        frame.render_widget(Paragraph::new(Line::from(spans)), area);
        return;
    }
    let cols = logo::cols_for(logo_rows);
    let [_, logo_area, _, text_area] = Layout::horizontal([
        Constraint::Length(2),
        Constraint::Length(cols),
        Constraint::Length(4),
        Constraint::Min(10),
    ])
    .areas(area);
    let logo_area = Rect::new(logo_area.x, logo_area.y + 1, logo_area.width, logo_rows);
    frame.render_widget(Paragraph::new(logo_lines(theme, logo_rows)), logo_area);

    let mut title = gradient_text(theme, "AIKU", Modifier::BOLD);
    title.push(Span::styled(format!("  {TOOL_NAME}"), theme.bold()));
    let mut lines = vec![
        Line::from(title),
        Line::styled(format!("{place} · v{version}"), theme.muted()),
        Line::styled(counts, theme.muted()),
    ];
    if let Some(catalog) = &app.catalog {
        lines.push(Line::raw(""));
        lines.push(identity_line(theme, &catalog.actor));
    }
    let top = (area.height.saturating_sub(lines.len() as u16)) / 2;
    let text_area = Rect::new(
        text_area.x,
        text_area.y + top,
        text_area.width,
        (lines.len() as u16).min(text_area.height),
    );
    frame.render_widget(Paragraph::new(lines), text_area);
}

/// Who is signed in: the name, then generation, grade, titles and access level, each in
/// the hue the site gives it (grades and 회장·부회장), quiet but easy to find.
fn identity_line(theme: &Theme, actor: &crate::catalog::Actor) -> Line<'static> {
    let mut spans = vec![
        Span::styled("● ", theme.accent()),
        Span::styled(actor.name.clone(), theme.bold()),
    ];
    let mut tags: Vec<(String, Style)> = Vec::new();
    if let Some(generation) = &actor.generation {
        tags.push((generation.clone(), Style::new()));
    }
    if let Some(label) = &actor.grade_label {
        let hue = actor.grade.as_deref().and_then(colors::tag_color);
        tags.push((label.clone(), tag_style(theme, hue)));
    }
    for title in &actor.positions {
        tags.push((title.clone(), tag_style(theme, colors::tag_color(title))));
    }
    for (text, style) in tags {
        spans.push(Span::styled("  ·  ", theme.muted()));
        spans.push(Span::styled(text, style));
    }
    spans.push(Span::raw("   "));
    spans.push(Span::styled(
        format!(" {} 권한 ", level_label(&actor.level)),
        theme.pill(colors::GREEN_LIGHT),
    ));
    Line::from(spans)
}

fn tag_style(theme: &Theme, hue: Option<colors::Rgb>) -> Style {
    match hue {
        Some(rgb) => Style::new()
            .fg(theme.color(rgb))
            .add_modifier(Modifier::BOLD),
        None => theme.bold(),
    }
}

fn draw_rule(frame: &mut Frame, theme: &Theme, area: Rect) {
    let width = area.width.max(2);
    let spans: Vec<Span> = (0..area.width)
        .map(|i| {
            Span::styled(
                "─",
                Style::new().fg(theme.color(colors::mix(
                    gradient(f32::from(i) / f32::from(width - 1)),
                    colors::LINE,
                    0.35,
                ))),
            )
        })
        .collect();
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn panel<'a>(theme: &Theme, title: &'a str, focused: bool) -> Block<'a> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme.border(focused))
        .title(Line::from(vec![
            Span::raw(" "),
            Span::styled(
                title,
                if focused {
                    theme.accent().add_modifier(Modifier::BOLD)
                } else {
                    theme.bold()
                },
            ),
            Span::raw(" "),
        ]))
        .padding(Padding::horizontal(1))
}

fn draw_body(frame: &mut Frame, app: &mut App, area: Rect) {
    let area = Rect::new(
        area.x + 1,
        area.y,
        area.width.saturating_sub(2),
        area.height,
    );
    if area.width >= TWO_PANES {
        let menu_width = (area.width * 34 / 100).clamp(28, 44);
        let [menu, _, pane] = Layout::horizontal([
            Constraint::Length(menu_width),
            Constraint::Length(1),
            Constraint::Min(30),
        ])
        .areas(area);
        draw_menu(frame, app, menu);
        draw_pane(frame, app, pane);
    } else if app.focus == Focus::Pane || (app.focus == Focus::Prompt && app.pane != Pane::Detail) {
        draw_pane(frame, app, area);
    } else {
        draw_menu(frame, app, area);
    }
}

fn draw_menu(frame: &mut Frame, app: &mut App, area: Rect) {
    let theme = app.theme;
    let focused = matches!(app.focus, Focus::Menu | Focus::Search);
    let block = panel(&theme, "명령", focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [search, _, list] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
    ])
    .areas(inner);

    let search_line = if app.focus == Focus::Search {
        Line::from(vec![
            Span::styled("검색 ", theme.accent().add_modifier(Modifier::BOLD)),
            Span::raw(app.search.clone()),
            Span::styled("▏", theme.accent()),
        ])
    } else if app.search.is_empty() {
        Line::from(vec![
            Span::styled("검색 ", theme.muted()),
            Span::styled(" / 키로 시작", theme.muted()),
        ])
    } else {
        Line::from(vec![
            Span::styled("검색 ", theme.muted()),
            Span::styled(app.search.clone(), theme.bold()),
            Span::styled(format!("  {}개", count_ops(&app.rows)), theme.muted()),
        ])
    };
    frame.render_widget(Paragraph::new(search_line), search);

    if app.rows.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::styled("일치하는 명령이 없습니다.", theme.muted())),
            list,
        );
        return;
    }
    let width = usize::from(list.width);
    let items: Vec<ListItem> = app
        .rows
        .iter()
        .map(|row| ListItem::new(menu_line(app, row, width)))
        .collect();
    let list_widget = List::new(items).highlight_style(theme.selected(focused));
    frame.render_stateful_widget(list_widget, list, &mut app.menu);
}

fn count_ops(rows: &[Row]) -> usize {
    rows.iter().filter(|r| matches!(r, Row::Op { .. })).count()
}

fn menu_line(app: &App, row: &Row, width: usize) -> Line<'static> {
    let theme = &app.theme;
    let indent = "  ".repeat(row.depth());
    match row {
        Row::Group {
            word, count, open, ..
        } => {
            let marker = if *open { "▾ " } else { "▸ " };
            let right = format!("{count}");
            let left_width = indent.width() + 2 + word.width();
            let gap = width.saturating_sub(left_width + right.width() + 1).max(1);
            Line::from(vec![
                Span::raw(indent),
                Span::styled(marker, theme.muted()),
                Span::styled(word.clone(), theme.bold()),
                Span::raw(" ".repeat(gap)),
                Span::styled(right, theme.muted()),
                Span::raw(" "),
            ])
        }
        Row::Op { index, word, .. } => {
            let allowed = app.op(*index).is_none_or(|op| op.allowed);
            let mut spans = vec![Span::raw(indent.clone()), Span::raw("  ")];
            if allowed {
                spans.push(Span::raw(word.clone()));
                let used = indent.width() + 2 + word.width();
                spans.push(Span::raw(" ".repeat(width.saturating_sub(used))));
            } else {
                let tag = "권한 없음";
                let used = indent.width() + 2 + word.width() + tag.width() + 1;
                spans.push(Span::styled(
                    word.clone(),
                    theme.muted().add_modifier(Modifier::DIM),
                ));
                spans.push(Span::raw(" ".repeat(width.saturating_sub(used).max(1))));
                spans.push(Span::styled(tag, theme.muted().add_modifier(Modifier::DIM)));
                spans.push(Span::raw(" "));
            }
            Line::from(spans)
        }
    }
}

fn draw_pane(frame: &mut Frame, app: &mut App, area: Rect) {
    let focused = app.focus == Focus::Pane;
    match (app.pane, app.selected().cloned()) {
        (Pane::Result, _) if app.result.is_some() => draw_result(frame, app, area, focused),
        (Pane::Form, Some(Row::Op { index, .. })) => draw_form(frame, app, area, index, focused),
        (_, Some(Row::Op { index, .. })) => draw_detail(frame, app, area, index),
        (_, Some(Row::Group { key, .. })) => draw_group(frame, app, area, &key),
        (_, None) => {
            let block = panel(&app.theme, "설명", false);
            frame.render_widget(block, area);
        }
    }
}

fn title_lines(theme: &Theme, op: &Operation, width: usize) -> Vec<Line<'static>> {
    let mut first = vec![
        Span::styled("aiku ", theme.muted()),
        Span::styled(op.words(), theme.bold()),
        Span::raw("  "),
        Span::styled(format!(" {} ", risk_label(&op.risk)), theme.risk(&op.risk)),
    ];
    if !op.allowed {
        first.push(Span::raw(" "));
        first.push(Span::styled(" 권한 없음 ", theme.pill(colors::LINE)));
    }
    let mut lines = vec![Line::from(first), Line::raw("")];
    for piece in wrap(&op.summary, width) {
        lines.push(Line::raw(piece));
    }
    lines
}

fn draw_detail(frame: &mut Frame, app: &App, area: Rect, index: usize) {
    let theme = &app.theme;
    let Some(op) = app.op(index) else {
        return;
    };
    let block = panel(theme, "설명", false);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = usize::from(inner.width);
    let mut lines = title_lines(theme, op, width);
    if op.risk == "high" {
        lines.push(Line::styled(HIGH_RISK_NOTE, theme.error()));
    }
    lines.push(Line::raw(""));
    let fields = op.fields();
    lines.push(Line::styled(
        "인자",
        theme.teal().add_modifier(Modifier::BOLD),
    ));
    if fields.is_empty() {
        lines.push(Line::styled("  없음", theme.muted()));
    }
    let flag_width = fields
        .iter()
        .map(|f| f.flag().width() + 2)
        .max()
        .unwrap_or(0)
        .min(22);
    for field in &fields {
        let flag = render::pad_right(&format!("--{}", field.flag()), flag_width);
        let mut spans = vec![
            Span::raw("  "),
            Span::styled(flag, theme.accent()),
            Span::raw("  "),
            Span::styled(render::pad_right(&field.type_label(), 6), theme.muted()),
        ];
        if field.required {
            spans.push(Span::styled(" 필수", theme.bold()));
        }
        lines.push(Line::from(spans));
        if let Some(description) = &field.description {
            for piece in wrap(description, width.saturating_sub(6)) {
                lines.push(Line::styled(format!("      {piece}"), theme.muted()));
            }
        }
        if !field.choices.is_empty() {
            lines.push(Line::styled(
                format!("      허용되는 값: {}", field.choices.join(", ")),
                theme.muted(),
            ));
        }
    }
    if !op.examples.is_empty() {
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            "사용 예시",
            theme.teal().add_modifier(Modifier::BOLD),
        ));
        for example in &op.examples {
            for (i, piece) in wrap(example, width.saturating_sub(4)).iter().enumerate() {
                let indent = if i == 0 { "  " } else { "    " };
                lines.push(Line::raw(format!("{indent}{piece}")));
            }
        }
    }
    lines.push(Line::raw(""));
    if op.allowed && !op.uploads.is_empty() {
        for piece in wrap(&cli::uploads_note(op), width) {
            lines.push(Line::styled(piece, theme.muted()));
        }
    } else if op.allowed {
        lines.push(Line::from(vec![
            Span::styled("입력창", theme.bold()),
            Span::styled("에 직접 입력할 수 있습니다: ", theme.muted()),
            Span::styled(example_line(op), theme.accent()),
        ]));
        lines.push(Line::from(vec![
            Span::styled("목록에서 Enter", theme.bold()),
            Span::styled("를 누르면 인자 입력 양식이 열립니다.", theme.muted()),
        ]));
    } else {
        lines.push(Line::styled(
            "현재 권한 단계로 실행할 수 없는 명령입니다.",
            theme.muted(),
        ));
    }
    frame.render_widget(Paragraph::new(lines), inner);
}

/// The line to type for an operation: its words and its required flags.
fn example_line(op: &Operation) -> String {
    let mut line = op.words();
    for field in op.fields().iter().filter(|f| f.required) {
        line.push_str(&format!(
            " --{} <{}>",
            cli::flag_of(field),
            field.type_label()
        ));
    }
    line
}

fn draw_group(frame: &mut Frame, app: &App, area: Rect, key: &str) {
    let theme = &app.theme;
    let block = panel(theme, "설명", false);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let Some(catalog) = &app.catalog else {
        return;
    };
    let width = usize::from(inner.width);
    let mut lines = vec![
        Line::from(vec![
            Span::styled("aiku ", theme.muted()),
            Span::styled(key.to_string(), theme.bold()),
        ]),
        Line::raw(""),
    ];
    let prefix = format!("{key} ");
    for op in catalog
        .operations
        .iter()
        .filter(|op| op.words().starts_with(&prefix))
    {
        let rest = op.words()[prefix.len()..].to_string();
        let style = if op.allowed {
            theme.accent()
        } else {
            theme.muted().add_modifier(Modifier::DIM)
        };
        lines.push(Line::styled(rest, style));
        let summary = if op.allowed {
            op.summary.clone()
        } else {
            format!("권한 없음 · {}", op.summary)
        };
        for piece in wrap(&summary, width.saturating_sub(2)) {
            lines.push(Line::styled(format!("  {piece}"), theme.muted()));
        }
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled("Enter 접기·펴기", theme.muted()));
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_form(frame: &mut Frame, app: &App, area: Rect, index: usize, focused: bool) {
    let theme = &app.theme;
    let (Some(op), Some(form)) = (app.op(index), app.form()) else {
        return;
    };
    let block = panel(theme, "실행", focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = usize::from(inner.width);
    let mut lines = title_lines(theme, op, width);
    lines.push(Line::raw(""));
    let mut cursor_line = 0usize;
    if form.fields.is_empty() {
        lines.push(Line::styled("인자가 없습니다.", theme.muted()));
        lines.push(Line::raw(""));
    }
    for (i, field) in form.fields.iter().enumerate() {
        let active = focused && form.cursor == i;
        if active {
            cursor_line = lines.len();
        }
        let mut label = vec![
            Span::styled(
                field.name.clone(),
                if active {
                    theme.accent().add_modifier(Modifier::BOLD)
                } else {
                    theme.bold()
                },
            ),
            Span::styled(format!("  {}", field.type_label()), theme.muted()),
        ];
        if field.required {
            label.push(Span::styled(" · 필수", theme.muted()));
        }
        lines.push(Line::from(label));

        let value = &form.values[i];
        let choosing = field.kind == Kind::Boolean || !field.choices.is_empty();
        let shown = if value.is_empty() {
            if choosing {
                "(미지정)".to_string()
            } else {
                String::new()
            }
        } else {
            value.clone()
        };
        let mut input = vec![Span::styled(
            if active { "› " } else { "  " },
            theme.accent(),
        )];
        let room = width.saturating_sub(6);
        if choosing {
            input.push(Span::styled(
                if active { "‹ " } else { "  " },
                theme.muted(),
            ));
            input.push(Span::styled(
                fit(&shown, room),
                if value.is_empty() {
                    theme.muted()
                } else {
                    Style::new()
                },
            ));
            if active {
                input.push(Span::styled(" ›", theme.muted()));
            }
        } else {
            // Long values show their end, where the typing is.
            let text = if shown.width() > room {
                let mut tail: Vec<char> = Vec::new();
                let mut used = 0;
                for ch in shown.chars().rev() {
                    let w = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
                    if used + w + 1 > room {
                        break;
                    }
                    used += w;
                    tail.push(ch);
                }
                format!("…{}", tail.into_iter().rev().collect::<String>())
            } else {
                shown
            };
            input.push(Span::raw(text));
            if active {
                input.push(Span::styled("▏", theme.accent()));
            }
        }
        lines.push(Line::from(input));
        let note = match (&form.errors[i], &field.description) {
            (Some(error), _) => Some((error.clone(), theme.error())),
            (None, Some(description)) => Some((description.clone(), theme.muted())),
            (None, None) => None,
        };
        if let Some((text, style)) = note {
            for piece in wrap(&text, width.saturating_sub(4)) {
                lines.push(Line::styled(format!("    {piece}"), style));
            }
        }
        lines.push(Line::raw(""));
    }

    let running = app.running.as_ref().filter(|r| r.op == index);
    let on_button = focused && form.on_button();
    if on_button {
        cursor_line = lines.len();
    }
    let label = match running {
        Some(running) => format!(" {} {} ", app.spinner(), running.label()),
        None if op.is_write() => " 확인 후 실행 ".to_string(),
        None => " 실행 ".to_string(),
    };
    let button_style = if running.is_some() || on_button {
        theme.pill(colors::GREEN)
    } else {
        theme.pill(colors::LINE)
    };
    lines.push(Line::from(vec![
        Span::styled(label, button_style),
        Span::styled(
            if on_button {
                "  Enter"
            } else {
                "  Ctrl+R 바로 실행"
            },
            theme.muted(),
        ),
    ]));

    let height = usize::from(inner.height);
    let scroll = cursor_line.saturating_sub(height.saturating_sub(4));
    frame.render_widget(Paragraph::new(lines).scroll((scroll as u16, 0)), inner);
}

/// Rendered lines in the theme's colours.
fn styled(theme: &Theme, lines: Vec<render::Line>) -> Vec<Line<'static>> {
    let span = |seg: Seg| Span::styled(seg.text, theme.tone(seg.tone));
    lines
        .into_iter()
        .map(|line| Line::from(line.into_iter().map(span).collect::<Vec<_>>()))
        .collect()
}

fn draw_result(frame: &mut Frame, app: &mut App, area: Rect, focused: bool) {
    let theme = app.theme;
    let Some(result) = app.result.as_mut() else {
        return;
    };
    let words = app
        .catalog
        .as_ref()
        .and_then(|c| c.operations.get(result.op))
        .map(Operation::words)
        .unwrap_or_default();
    let title = format!("결과 · {words}");
    let block = panel(&theme, &title, focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let width = usize::from(inner.width);
    let lines: Vec<Line> = match &result.outcome {
        Err(failure) => {
            let mut lines = vec![
                Line::from(vec![Span::styled(
                    format!(" {} ", failure.code),
                    theme.pill(colors::RED),
                )]),
                Line::raw(""),
            ];
            for piece in wrap(&failure.detail, width) {
                lines.push(Line::raw(piece));
            }
            lines
        }
        Ok(value) if result.raw => serde_json::to_string_pretty(value)
            .unwrap_or_default()
            .lines()
            .map(|l| Line::raw(l.to_string()))
            .collect(),
        Ok(value) => styled(&theme, render::render(value, width)),
    };
    let max_scroll = lines.len().saturating_sub(usize::from(inner.height)) as u16;
    result.scroll = result.scroll.min(max_scroll);
    frame.render_widget(Paragraph::new(lines).scroll((result.scroll, 0)), inner);
}

fn draw_sign_in(frame: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let width = area.width.saturating_sub(4).min(64);
    let height = 11.min(area.height);
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    let block = panel(theme, "로그인", true).padding(Padding::new(2, 2, 1, 0));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let text = vec![
        Line::styled("로그인이 필요합니다", theme.bold()),
        Line::raw(""),
        Line::raw("AIKU 명령은 aiku.kr에 로그인한 회원만 사용할 수 있습니다."),
        Line::raw("Enter를 누르면 브라우저가 열리고 코드가 표시됩니다."),
        Line::raw("코드가 일치하는지 확인한 후 연결을 승인하세요."),
        Line::raw(""),
        Line::from(vec![
            Span::styled(" Enter ", theme.pill(colors::GREEN)),
            Span::styled(" 로그인   ", theme.muted()),
            Span::styled("q", theme.bold()),
            Span::styled(" 종료", theme.muted()),
        ]),
    ];
    frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }), inner);
}

/// The question before a write: what the database says it would do, or the arguments when
/// it has no dry run. What does not fit scrolls, over an answer line that stays.
fn draw_confirm(frame: &mut Frame, app: &mut App, body: Rect) {
    let theme = app.theme;
    let Some(confirm) = app.confirm.as_mut() else {
        return;
    };
    let catalog = app.catalog.as_ref();
    let Some(op) = catalog.and_then(|c| c.operations.get(confirm.op)) else {
        return;
    };
    let width = body.width.saturating_sub(6).min(CONFIRM_WIDTH);
    // Inside the border and the padding.
    let room = usize::from(width.saturating_sub(6));
    let lines = match &confirm.plan {
        Some(plan) => {
            // The warnings come before the rest, so that they are seen without scrolling.
            let mut lines = cli::plan_head(op);
            lines.extend(cli::plan_warnings(plan, room));
            lines.extend(cli::plan_body(plan, room));
            lines
        }
        None => cli::preview_lines(op, &confirm.args, room),
    };
    let total = lines.len();
    let height = (total.min(usize::from(u16::MAX) - 5) as u16 + 5).min(body.height);
    let rect = Rect::new(
        body.x + (body.width - width) / 2,
        body.y + body.height.saturating_sub(height) / 2,
        width,
        height,
    );
    frame.render_widget(Clear, rect);
    let border = if op.risk == "high" {
        theme.error()
    } else {
        Style::new().fg(theme.color(colors::AMBER))
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(border)
        .title(Line::styled(" 실행하시겠습니까? ", theme.bold()))
        .padding(Padding::new(2, 2, 1, 0));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let [text, _, answer] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);

    let hidden = total.saturating_sub(usize::from(text.height));
    confirm.scroll = confirm.scroll.min(hidden as u16);
    let shown = Paragraph::new(styled(&theme, lines)).scroll((confirm.scroll, 0));
    frame.render_widget(shown, text);

    let mut keys = vec![
        Span::styled(" y ", theme.pill(colors::GREEN)),
        Span::styled(" 실행   ", theme.muted()),
        Span::styled("n", theme.bold()),
        Span::styled(" 취소", theme.muted()),
    ];
    if hidden > 0 {
        let seen = usize::from(confirm.scroll) + usize::from(text.height);
        keys.push(Span::styled("   ↑↓", theme.bold()));
        keys.push(Span::styled(
            format!(" 스크롤 ({seen}/{total}행)"),
            theme.muted(),
        ));
    }
    frame.render_widget(Paragraph::new(Line::from(keys)), answer);
}

fn draw_status(frame: &mut Frame, app: &App, area: Rect, with_identity: bool) {
    let theme = &app.theme;
    let mut left: Vec<Span> = vec![Span::raw(" ")];
    match &app.catalog {
        Some(_) if !with_identity => {}
        Some(catalog) => {
            let actor = &catalog.actor;
            left.push(Span::styled("● ", theme.accent()));
            left.push(Span::styled(actor.name.clone(), theme.bold()));
            if let Some(generation) = &actor.generation {
                left.push(Span::styled(format!(" {generation}"), theme.muted()));
            }
            left.push(Span::raw(" "));
            left.push(Span::styled(
                format!(" {} ", level_label(&actor.level)),
                theme.pill(colors::GREEN_LIGHT),
            ));
        }
        None => {
            left.push(Span::styled("○ ", theme.muted()));
            left.push(Span::styled("로그인 안 됨", theme.muted()));
        }
    }
    if let Some(base) = &app.base_label {
        left.push(Span::styled(format!("  {base}"), theme.muted()));
    }
    if let Some(running) = &app.running {
        left.push(Span::styled(
            format!("  {} {}", app.spinner(), running.label()),
            theme.accent(),
        ));
    } else if let Some((message, error)) = &app.status {
        left.push(Span::raw("  "));
        left.push(Span::styled(
            message.clone(),
            if *error {
                theme.error()
            } else {
                theme.accent()
            },
        ));
    }
    let hints: &[(&str, &str)] = if !app.signed_in() {
        &[("Enter", "로그인"), ("q", "종료")]
    } else if app.confirm.is_some() {
        &[("y", "실행"), ("n", "취소"), ("↑↓", "스크롤")]
    } else {
        match (app.focus, app.pane) {
            (Focus::Prompt, _) => &[
                ("Tab", "완성"),
                ("↑↓", "이전 명령"),
                ("Enter", "실행"),
                ("Esc", "목록"),
            ],
            (Focus::Search, _) => &[("Enter", "목록"), ("Esc", "지우기")],
            (Focus::Pane, Pane::Form) => &[
                ("↑↓", "항목"),
                ("←→", "선택"),
                ("Enter", "다음·실행"),
                ("Esc", "목록"),
                ("\"\"", "빈 값"),
            ],
            (Focus::Pane, Pane::Result) => &[("↑↓", "스크롤"), ("r", "JSON"), ("Esc", "양식")],
            _ => &[
                ("↑↓", "이동"),
                ("Enter", "열기"),
                ("/", "검색"),
                ("Esc", "입력창"),
                ("q", "종료"),
            ],
        }
    };
    let left_width: usize = left.iter().map(|s| s.content.width()).sum();
    let mut right: Vec<Span> = Vec::new();
    let mut right_width = 0;
    for (key, label) in hints {
        let w = key.width() + label.width() + 3;
        if left_width + right_width + w + 1 > usize::from(area.width) {
            break;
        }
        right.push(Span::styled(key.to_string(), theme.bold()));
        right.push(Span::styled(format!(" {label}  "), theme.muted()));
        right_width += w;
    }
    let gap = usize::from(area.width).saturating_sub(left_width + right_width);
    let mut spans = left;
    spans.push(Span::raw(" ".repeat(gap)));
    spans.extend(right);
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// The command line: a rounded box with `›`, the text with the real cursor, and the
/// rest of the highlighted completion in grey after it.
fn draw_prompt(frame: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let focused = app.focus == Focus::Prompt;
    let area = Rect::new(
        area.x + 1,
        area.y,
        area.width.saturating_sub(2),
        area.height,
    );
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme.border(focused))
        .padding(Padding::horizontal(1));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let marker = Span::styled("› ", theme.accent().add_modifier(Modifier::BOLD));
    let room = usize::from(inner.width).saturating_sub(2);
    let prompt = &app.prompt;
    if prompt.text.is_empty() {
        let hint = if focused {
            "명령을 입력하세요 · 예: seasons resolve · help"
        } else {
            "Esc 또는 Tab으로 명령 입력"
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                marker,
                Span::styled(fit(hint, room), theme.muted()),
            ])),
            inner,
        );
        if focused && app.confirm.is_none() {
            frame.set_cursor_position((inner.x + 2, inner.y));
        }
        return;
    }
    // Long lines scroll so the cursor stays in view.
    let before = prompt.before_cursor();
    let after = &prompt.text[before.len()..];
    let mut shown_before: String = before.to_string();
    while shown_before.width() + 1 > room && !shown_before.is_empty() {
        shown_before.remove(0);
    }
    let ghost = app
        .completion()
        .filter(|_| after.is_empty())
        .and_then(|c| {
            let item = c.items.get(prompt.highlight)?;
            item.text.strip_prefix(&c.word).map(str::to_string)
        })
        .unwrap_or_default();
    let used = shown_before.width();
    let spans = vec![
        marker,
        Span::raw(shown_before),
        Span::raw(fit(after, room.saturating_sub(used))),
        Span::styled(
            fit(&ghost, room.saturating_sub(used + after.width())),
            theme.muted(),
        ),
    ];
    frame.render_widget(Paragraph::new(Line::from(spans)), inner);
    if focused && app.confirm.is_none() {
        frame.set_cursor_position((inner.x + 2 + used as u16, inner.y));
    }
}

/// The completions above the command line, as in a code agent's prompt: up to eight,
/// scrolled around the highlighted one, each with a short note.
fn draw_completions(frame: &mut Frame, app: &App, body: Rect, line: Rect) {
    let Some(completion) = app.completion() else {
        return;
    };
    let theme = &app.theme;
    const VISIBLE: usize = 8;
    let total = completion.items.len();
    if total == 0 && completion.hint.is_none() {
        return;
    }
    let rows = if total == 0 { 1 } else { total.min(VISIBLE) };
    // The same left edge and width as the command line's box, sitting on top of it.
    let width = line.width.saturating_sub(2);
    let height = (rows as u16 + 2).min(body.height);
    let rect = Rect::new(line.x + 1, line.y.saturating_sub(height), width, height);
    frame.render_widget(Clear, rect);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme.border(false))
        .padding(Padding::horizontal(1));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let room = usize::from(inner.width);
    if total == 0 {
        let hint = completion.hint.unwrap_or_default();
        frame.render_widget(
            Paragraph::new(Line::styled(fit(&hint, room), theme.muted())),
            inner,
        );
        return;
    }
    let highlight = app.prompt.highlight.min(total - 1);
    let first = highlight.saturating_sub(VISIBLE - 1);
    let word_width = completion
        .items
        .iter()
        .map(|s| s.text.width())
        .max()
        .unwrap_or(0)
        .min(room / 2);
    let lines: Vec<Line> = completion
        .items
        .iter()
        .enumerate()
        .skip(first)
        .take(VISIBLE)
        .map(|(i, item)| {
            let selected = i == highlight;
            let word_style = if item.dim {
                theme.muted().add_modifier(Modifier::DIM)
            } else if item.kind == SuggestionKind::Flag || item.kind == SuggestionKind::Value {
                theme.accent()
            } else {
                theme.bold()
            };
            let mut note = item.note.clone();
            if item.dim {
                note = format!("권한 없음 · {note}");
            }
            let text = render::pad_right(&fit(&item.text, word_width), word_width);
            let rest = room.saturating_sub(word_width + 2);
            let line = Line::from(vec![
                Span::styled(text, word_style),
                Span::raw("  "),
                Span::styled(render::pad_right(&fit(&note, rest), rest), theme.muted()),
            ]);
            if selected {
                line.style(theme.selected(false))
            } else {
                line
            }
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
}
