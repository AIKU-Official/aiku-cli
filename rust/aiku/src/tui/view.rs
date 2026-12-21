//! Drawing the TUI: header with the logo, the command menu, the pane (details, form or
//! result), the confirmation of a write and the status bar.

use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, List, ListItem, Padding, Paragraph, Wrap};
use ratatui::Frame;
use unicode_width::UnicodeWidthStr;

use crate::catalog::{level_label, risk_label, Operation};
use crate::colors::{self, gradient};
use crate::render::{self, fit, wrap};
use crate::schema::Kind;
use crate::{cli, logo};

use super::app::{App, Focus, Pane, Row};
use super::theme::Theme;

/// What the header calls the tool, after the AIKU wordmark.
const TOOL_NAME: &str = "Command Line Interface";

/// Below this the screen asks to be made larger.
pub const MIN_WIDTH: u16 = 40;
pub const MIN_HEIGHT: u16 = 12;
/// From this width the menu and the pane sit side by side.
const TWO_PANES: u16 = 80;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let text = vec![
            Line::styled("창이 너무 작습니다", app.theme.bold()),
            Line::styled(
                format!("{MIN_WIDTH}×{MIN_HEIGHT} 이상으로 키워 주세요"),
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
    let [header, rule, body, status] = Layout::vertical([
        Constraint::Length(header_height),
        Constraint::Length(1),
        Constraint::Min(4),
        Constraint::Length(1),
    ])
    .areas(area);

    draw_header(frame, app, header, logo_rows);
    draw_rule(frame, &app.theme, rule);
    if app.signed_in() {
        draw_body(frame, app, body);
    } else {
        draw_sign_in(frame, app, body);
    }
    draw_status(frame, app, status);
    if app.confirm.is_some() {
        draw_confirm(frame, app, body);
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
    let lines = vec![
        Line::from(title),
        Line::styled(format!("{place} · v{version}"), theme.muted()),
        Line::styled(counts, theme.muted()),
    ];
    let top = (area.height.saturating_sub(lines.len() as u16)) / 2;
    let text_area = Rect::new(
        text_area.x,
        text_area.y + top,
        text_area.width,
        (lines.len() as u16).min(text_area.height),
    );
    frame.render_widget(Paragraph::new(lines), text_area);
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
    } else if app.focus == Focus::Pane {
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
            Span::styled("찾기 ", theme.accent().add_modifier(Modifier::BOLD)),
            Span::raw(app.search.clone()),
            Span::styled("▏", theme.accent()),
        ])
    } else if app.search.is_empty() {
        Line::from(vec![
            Span::styled("찾기 ", theme.muted()),
            Span::styled(" / 를 누르고 입력", theme.muted()),
        ])
    } else {
        Line::from(vec![
            Span::styled("찾기 ", theme.muted()),
            Span::styled(app.search.clone(), theme.bold()),
            Span::styled(format!("  {}개", count_ops(&app.rows)), theme.muted()),
        ])
    };
    frame.render_widget(Paragraph::new(search_line), search);

    if app.rows.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::styled("맞는 명령이 없습니다.", theme.muted())),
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
        lines.push(Line::styled(
            "aiku.kr에서 운영진이 확인해야 반영됩니다.",
            theme.muted(),
        ));
    }
    lines.push(Line::raw(""));
    let fields = crate::schema::fields(&op.input);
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
                format!("      고를 수 있는 값: {}", field.choices.join(", ")),
                theme.muted(),
            ));
        }
    }
    if !op.examples.is_empty() {
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            "이럴 때 씁니다",
            theme.teal().add_modifier(Modifier::BOLD),
        ));
        for example in &op.examples {
            lines.push(Line::raw(format!("  “{example}”")));
        }
    }
    lines.push(Line::raw(""));
    if op.allowed {
        lines.push(Line::from(vec![
            Span::styled("Enter", theme.bold()),
            Span::styled(" 를 누르면 인자를 넣는 양식이 열립니다.", theme.muted()),
        ]));
    } else {
        lines.push(Line::styled(
            "지금 권한 단계로는 실행할 수 없는 명령입니다.",
            theme.muted(),
        ));
    }
    frame.render_widget(Paragraph::new(lines), inner);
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
        lines.push(Line::styled("넣을 인자가 없습니다.", theme.muted()));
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
                "(고르지 않음)".to_string()
            } else {
                String::new()
            }
        } else if field.kind == Kind::Boolean {
            if value == "true" { "예" } else { "아니오" }.to_string()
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

    let running = app.running.as_ref().is_some_and(|r| r.op == index);
    let on_button = focused && form.on_button();
    if on_button {
        cursor_line = lines.len();
    }
    let label = if running {
        format!(" {} 실행 중… ", app.spinner())
    } else if op.is_write() {
        " 확인하고 실행 ".to_string()
    } else {
        " 실행 ".to_string()
    };
    let button_style = if running || on_button {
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
        Ok(value) => render::render(value, width)
            .into_iter()
            .map(|line| {
                Line::from(
                    line.into_iter()
                        .map(|seg| Span::styled(seg.text, theme.tone(seg.tone)))
                        .collect::<Vec<_>>(),
                )
            })
            .collect(),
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
        Line::raw("AIKU 명령은 aiku.kr에 로그인한 회원만 쓸 수 있습니다."),
        Line::raw("Enter를 누르면 브라우저가 열리고 코드가 나옵니다."),
        Line::raw("같은 코드인지 확인하고 연결을 누르세요."),
        Line::raw(""),
        Line::from(vec![
            Span::styled(" Enter ", theme.pill(colors::GREEN)),
            Span::styled(" 로그인   ", theme.muted()),
            Span::styled("q", theme.bold()),
            Span::styled(" 끝내기", theme.muted()),
        ]),
    ];
    frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }), inner);
}

fn draw_confirm(frame: &mut Frame, app: &App, body: Rect) {
    let theme = &app.theme;
    let Some((index, args)) = &app.confirm else {
        return;
    };
    let Some(op) = app.op(*index) else {
        return;
    };
    let preview = cli::preview_lines(op, args);
    let width = body.width.saturating_sub(6).min(72);
    let height = (preview.len() as u16 + 5).min(body.height);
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
        .title(Line::styled(" 실행할까요? ", theme.bold()))
        .padding(Padding::new(2, 2, 1, 0));
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let mut lines: Vec<Line> = preview
        .into_iter()
        .map(|line| {
            Line::from(
                line.into_iter()
                    .map(|seg| Span::styled(seg.text, theme.tone(seg.tone)))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::styled(" y ", theme.pill(colors::GREEN)),
        Span::styled(" 실행   ", theme.muted()),
        Span::styled("n", theme.bold()),
        Span::styled(" 취소", theme.muted()),
    ]));
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_status(frame: &mut Frame, app: &App, area: Rect) {
    let theme = &app.theme;
    let mut left: Vec<Span> = vec![Span::raw(" ")];
    match &app.catalog {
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
    if let Some((message, error)) = &app.status {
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
        &[("Enter", "로그인"), ("q", "끝내기")]
    } else if app.confirm.is_some() {
        &[("y", "실행"), ("n", "취소")]
    } else {
        match (app.focus, app.pane) {
            (Focus::Search, _) => &[("Enter", "목록으로"), ("Esc", "지우기")],
            (Focus::Pane, Pane::Form) => &[
                ("↑↓", "칸"),
                ("←→", "고르기"),
                ("Enter", "다음·실행"),
                ("Esc", "목록"),
            ],
            (Focus::Pane, Pane::Result) => &[("↑↓", "스크롤"), ("r", "JSON"), ("Esc", "양식")],
            _ => &[
                ("↑↓", "이동"),
                ("Enter", "열기"),
                ("/", "찾기"),
                ("q", "끝내기"),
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
