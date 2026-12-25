//! A result as lines a person reads: a table for a list of rows, `key  value` lines for
//! an object. Widths are display widths, so Korean lines up. The CLI prints these lines
//! with colour; the TUI shows the same lines in its result view.

use serde_json::{Map, Value};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Key,
    Muted,
    Header,
    Title,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seg {
    pub text: String,
    pub tone: Tone,
}

pub type Line = Vec<Seg>;

fn seg(text: impl Into<String>, tone: Tone) -> Seg {
    Seg {
        text: text.into(),
        tone,
    }
}

/// The plain text of a line, for tests and for terminals without colour.
pub fn plain(line: &Line) -> String {
    line.iter().map(|s| s.text.as_str()).collect()
}

/// Renders a value to fit `width` columns (`usize::MAX` for no limit).
pub fn render(value: &Value, width: usize) -> Vec<Line> {
    let mut out = Vec::new();
    match value {
        Value::Array(items) if items.is_empty() => {
            out.push(vec![seg("결과가 없습니다.", Tone::Muted)]);
        }
        Value::Array(items) if items.iter().all(Value::is_object) => {
            let rows: Vec<&Map<String, Value>> =
                items.iter().filter_map(Value::as_object).collect();
            table(&rows, 0, width, &mut out);
            out.push(vec![seg(format!("{}건", rows.len()), Tone::Muted)]);
        }
        other => block(other, 0, width, &mut out),
    }
    out
}

fn block(value: &Value, indent: usize, width: usize, out: &mut Vec<Line>) {
    match value {
        Value::Object(map) if map.is_empty() => {
            out.push(vec![
                seg(pad_left(indent), Tone::Plain),
                seg("(비어 있음)", Tone::Muted),
            ]);
        }
        Value::Object(map) => object(map, indent, width, out),
        Value::Array(items) if items.is_empty() => {
            out.push(vec![
                seg(pad_left(indent), Tone::Plain),
                seg("(없음)", Tone::Muted),
            ]);
        }
        Value::Array(items) if items.iter().all(Value::is_object) => {
            let rows: Vec<&Map<String, Value>> =
                items.iter().filter_map(Value::as_object).collect();
            table(&rows, indent, width, out);
        }
        Value::Array(items) if items.iter().all(is_scalar) => {
            for item in items {
                out.push(vec![
                    seg(pad_left(indent), Tone::Plain),
                    seg("• ", Tone::Muted),
                    scalar_seg(item),
                ]);
            }
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                out.push(vec![
                    seg(pad_left(indent), Tone::Plain),
                    seg(format!("{}.", i + 1), Tone::Muted),
                ]);
                block(item, indent + 2, width, out);
            }
        }
        scalar => {
            for piece in wrap(&scalar_text(scalar), width.saturating_sub(indent)) {
                out.push(vec![
                    seg(pad_left(indent), Tone::Plain),
                    seg(piece, tone_of(scalar)),
                ]);
            }
        }
    }
}

fn is_scalar(value: &Value) -> bool {
    !matches!(value, Value::Object(_) | Value::Array(_))
}

/// Inline in a `key  value` line: scalars, lists of scalars and empty containers.
fn is_inline(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.is_empty(),
        Value::Array(items) => items.iter().all(is_scalar),
        _ => true,
    }
}

fn object(map: &Map<String, Value>, indent: usize, width: usize, out: &mut Vec<Line>) {
    let key_width = map
        .iter()
        .filter(|(_, v)| is_inline(v))
        .map(|(k, _)| k.width())
        .max()
        .unwrap_or(0)
        .min(24);
    let value_width = width.saturating_sub(indent + key_width + 2).max(16);
    let mut nested = Vec::new();
    for (key, value) in map {
        if !is_inline(value) {
            nested.push((key, value));
            continue;
        }
        let text = cell_text(value);
        let pieces = wrap(&text, value_width);
        for (i, piece) in pieces.into_iter().enumerate() {
            let label = if i == 0 {
                pad_right(&fit(key, key_width), key_width)
            } else {
                pad_left(key_width)
            };
            out.push(vec![
                seg(pad_left(indent), Tone::Plain),
                seg(label, Tone::Key),
                seg("  ", Tone::Plain),
                seg(piece, tone_of(value)),
            ]);
        }
    }
    for (key, value) in nested {
        if !out.is_empty() {
            out.push(Vec::new());
        }
        let count = match value {
            Value::Array(items) => format!(" {}건", items.len()),
            _ => String::new(),
        };
        out.push(vec![
            seg(pad_left(indent), Tone::Plain),
            seg(key.clone(), Tone::Title),
            seg(count, Tone::Muted),
        ]);
        block(value, indent + 2, width, out);
    }
}

fn table(rows: &[&Map<String, Value>], indent: usize, width: usize, out: &mut Vec<Line>) {
    let mut columns: Vec<&str> = Vec::new();
    for row in rows {
        for key in row.keys() {
            if !columns.contains(&key.as_str()) {
                columns.push(key);
            }
        }
    }
    let cells: Vec<Vec<(String, Tone)>> = rows
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|c| match row.get(*c) {
                    None | Some(Value::Null) => ("-".to_string(), Tone::Muted),
                    Some(v) => (cell_text(v), Tone::Plain),
                })
                .collect()
        })
        .collect();
    let numeric: Vec<bool> = columns
        .iter()
        .map(|c| {
            let mut seen = false;
            for row in rows {
                match row.get(*c) {
                    Some(Value::Number(_)) => seen = true,
                    None | Some(Value::Null) => {}
                    Some(_) => return false,
                }
            }
            seen
        })
        .collect();
    let mut widths: Vec<usize> = columns
        .iter()
        .enumerate()
        .map(|(i, c)| {
            cells
                .iter()
                .map(|row| row[i].0.width())
                .chain(std::iter::once(c.width()))
                .max()
                .unwrap_or(1)
                .min(60)
        })
        .collect();
    let gap = 2;
    let available = width.saturating_sub(indent);
    let total = |w: &[usize]| w.iter().sum::<usize>() + gap * w.len().saturating_sub(1);
    while total(&widths) > available {
        let (widest, &w) = widths
            .iter()
            .enumerate()
            .max_by_key(|(_, w)| **w)
            .expect("at least one column");
        if w <= 4 {
            break;
        }
        widths[widest] = w - 1;
    }
    let line_of = |texts: Vec<(String, Tone)>| -> Line {
        let mut line = vec![seg(pad_left(indent), Tone::Plain)];
        let last = texts.len().saturating_sub(1);
        for (i, (text, tone)) in texts.into_iter().enumerate() {
            let text = fit(&text, widths[i]);
            let padded = if numeric[i] {
                pad_left_to(&text, widths[i])
            } else if i == last {
                text
            } else {
                pad_right(&text, widths[i])
            };
            line.push(seg(padded, tone));
            if i != last {
                line.push(seg(" ".repeat(gap), Tone::Plain));
            }
        }
        line
    };
    out.push(line_of(
        columns
            .iter()
            .map(|c| (c.to_string(), Tone::Header))
            .collect(),
    ));
    out.push(vec![
        seg(pad_left(indent), Tone::Plain),
        seg("─".repeat(total(&widths)), Tone::Muted),
    ]);
    for row in cells {
        out.push(line_of(row));
    }
}

fn scalar_text(value: &Value) -> String {
    match value {
        Value::Null => "-".into(),
        Value::Bool(true) => "true".into(),
        Value::Bool(false) => "false".into(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn cell_text(value: &Value) -> String {
    match value {
        Value::Array(items) if items.is_empty() => "(없음)".into(),
        Value::Array(items) if items.iter().all(is_scalar) => {
            items.iter().map(scalar_text).collect::<Vec<_>>().join(", ")
        }
        Value::Object(map) if map.is_empty() => "(비어 있음)".into(),
        Value::Array(_) | Value::Object(_) => value.to_string(),
        Value::String(s) => s.replace(['\n', '\r', '\t'], " "),
        scalar => scalar_text(scalar),
    }
}

fn tone_of(value: &Value) -> Tone {
    match value {
        Value::Null => Tone::Muted,
        Value::Array(items) if items.is_empty() => Tone::Muted,
        _ => Tone::Plain,
    }
}

fn scalar_seg(value: &Value) -> Seg {
    seg(scalar_text(value), tone_of(value))
}

fn pad_left(n: usize) -> String {
    " ".repeat(n)
}

/// Pads with spaces on the right to `width` display columns.
pub fn pad_right(text: &str, width: usize) -> String {
    let w = text.width();
    if w >= width {
        text.to_string()
    } else {
        format!("{text}{}", " ".repeat(width - w))
    }
}

fn pad_left_to(text: &str, width: usize) -> String {
    let w = text.width();
    if w >= width {
        text.to_string()
    } else {
        format!("{}{text}", " ".repeat(width - w))
    }
}

/// Cuts `text` to `width` display columns, ending in "…" when it was cut.
pub fn fit(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut out = String::new();
    let mut used = 0;
    for ch in text.chars() {
        let w = ch.width().unwrap_or(0);
        if used + w + 1 > width {
            break;
        }
        out.push(ch);
        used += w;
    }
    out.push('…');
    out
}

/// Breaks text into pieces of at most `width` display columns, at spaces where it can.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(8);
    let mut pieces = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        let mut used = 0;
        for word in paragraph.split(' ') {
            let w = word.width();
            let space = usize::from(!line.is_empty());
            if used + space + w > width && !line.is_empty() {
                pieces.push(std::mem::take(&mut line));
                used = 0;
            }
            if !line.is_empty() {
                line.push(' ');
                used += 1;
            }
            if w > width {
                for ch in word.chars() {
                    let cw = ch.width().unwrap_or(0);
                    if used + cw > width {
                        pieces.push(std::mem::take(&mut line));
                        used = 0;
                    }
                    line.push(ch);
                    used += cw;
                }
            } else {
                line.push_str(word);
                used += w;
            }
        }
        pieces.push(line);
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn text(lines: &[Line]) -> Vec<String> {
        lines.iter().map(plain).collect()
    }

    #[test]
    fn a_list_of_rows_is_a_table_aligned_by_display_width() {
        let lines = render(
            &json!([
                { "name": "홍길동", "generation": "7기", "points": 3 },
                { "name": "Kim", "generation": "10기", "points": -12 }
            ]),
            80,
        );
        let text = text(&lines);
        assert_eq!(text[0], "name    generation  points");
        assert!(text[2].starts_with("홍길동  7기 ") && text[2].ends_with(" 3"));
        assert!(text[3].starts_with("Kim     10기 ") && text[3].ends_with(" -12"));
        assert_eq!(text[2].width(), 26);
        assert_eq!(text[3].width(), 26);
        assert_eq!(text[4], "2건");
    }

    #[test]
    fn an_object_is_key_value_lines_with_nested_sections() {
        let lines = render(
            &json!({
                "name": "홍길동",
                "linked": true,
                "note": null,
                "tags": ["LLM", "비전"],
                "projects": [{ "title": "A", "season": "26-1" }]
            }),
            80,
        );
        let text = text(&lines);
        assert_eq!(text[0], "name    홍길동");
        assert_eq!(text[1], "linked  true");
        assert_eq!(text[2], "note    -");
        assert_eq!(text[3], "tags    LLM, 비전");
        assert_eq!(text[5], "projects 1건");
        assert_eq!(text[6], "  title  season");
    }

    #[test]
    fn a_date_is_shown_as_precisely_as_it_is_kept() {
        let lines = render(
            &json!([{ "published_on": "2024" }, { "published_on": "2024-10" }, { "published_on": "2024-10-19" }]),
            80,
        );
        let text = text(&lines);
        let shown: Vec<&str> = text[2..5].iter().map(|line| line.trim()).collect();
        assert_eq!(shown, ["2024", "2024-10", "2024-10-19"]);
    }

    #[test]
    fn narrow_tables_cut_cells_with_an_ellipsis() {
        let lines = render(
            &json!([{ "summary": "아주 긴 설명이 들어가는 칸입니다 아주 긴 설명", "n": 1 }]),
            24,
        );
        let row = plain(&lines[2]);
        assert!(row.contains('…'));
        assert!(row.width() <= 24, "{row}");
    }

    #[test]
    fn wraps_korean_by_width() {
        assert_eq!(wrap("가나다라 마바사", 8), ["가나다라", "마바사"]);
    }
}
