//! A result as lines a person reads: a table for a list of rows, `key  value` lines for
//! an object. Widths are display widths, so Korean lines up. The CLI prints these lines
//! with colour; the TUI shows the same lines in its result view.
//!
//! In a limited width a table is only for rows it can show readably: columns without a
//! value are left out, and text may be cut, but a value without spaces (an id, an address,
//! a date) never is, since a part of it is of no use. Rows that need more room than there
//! is are each a block of `key  value` lines with every value whole. Without a limit (a
//! file or a pipe) every column and nested value is printed as it came.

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

/// A width that sets no limit: output to a file or a pipe.
pub const NO_LIMIT: usize = usize::MAX;

/// Text in a table is not cut shorter than this, so that a title can still be told.
const TEXT_FLOOR: usize = 20;
/// Nor is a column's own name.
const HEADER_FLOOR: usize = 8;
/// The widest a table's column gets when there is no limit.
const UNLIMITED_CELL: usize = 60;

pub fn seg(text: impl Into<String>, tone: Tone) -> Seg {
    Seg {
        text: text.into(),
        tone,
    }
}

/// The plain text of a line, for tests and for terminals without colour.
pub fn plain(line: &Line) -> String {
    line.iter().map(|s| s.text.as_str()).collect()
}

/// Renders a value to fit `width` columns ([`NO_LIMIT`] for a file or a pipe).
pub fn render(value: &Value, width: usize) -> Vec<Line> {
    let mut out = Vec::new();
    match value {
        Value::Array(items) if items.is_empty() => {
            out.push(vec![seg("결과가 없습니다.", Tone::Muted)]);
        }
        Value::Array(items) if items.iter().all(Value::is_object) => {
            let rows: Vec<&Map<String, Value>> =
                items.iter().filter_map(Value::as_object).collect();
            if !list(&rows, 0, width, &mut out) {
                out.push(Vec::new());
            }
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
            list(&rows, indent, width, out);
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
        pair(
            key,
            &cell_text(value),
            tone_of(value),
            (indent, key_width, value_width),
            out,
        );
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

/// One `key  value` line, and lines under it for the rest of a long value.
fn pair(
    key: &str,
    text: &str,
    tone: Tone,
    (indent, key_width, value_width): (usize, usize, usize),
    out: &mut Vec<Line>,
) {
    for (i, piece) in wrap(text, value_width).into_iter().enumerate() {
        let label = if i == 0 {
            pad_right(&fit(key, key_width), key_width)
        } else {
            pad_left(key_width)
        };
        out.push(vec![
            seg(pad_left(indent), Tone::Plain),
            seg(label, Tone::Key),
            seg("  ", Tone::Plain),
            seg(piece, tone),
        ]);
    }
}

/// Rows of the same kind: a table when it shows them readably, else a block for each.
/// Answers whether it was a table.
fn list(rows: &[&Map<String, Value>], indent: usize, width: usize, out: &mut Vec<Line>) -> bool {
    let mut columns: Vec<&str> = Vec::new();
    for row in rows {
        for key in row.keys() {
            if !columns.contains(&key.as_str()) {
                columns.push(key);
            }
        }
    }
    if width != NO_LIMIT {
        let kept: Vec<&str> = columns
            .iter()
            .copied()
            .filter(|c| rows.iter().any(|row| row.get(*c).is_some_and(has_value)))
            .collect();
        if !kept.is_empty() {
            columns = kept;
        }
    }
    let fits = table(rows, &columns, indent, width, out);
    if !fits {
        blocks(rows, &columns, indent, width, out);
    }
    fits
}

fn has_value(value: &Value) -> bool {
    !matches!(value, Value::Null) && value.as_str() != Some("")
}

/// Each row as `key  value` lines with its values whole, a blank line between rows. What
/// a row has no value for is left out of its block.
fn blocks(
    rows: &[&Map<String, Value>],
    columns: &[&str],
    indent: usize,
    width: usize,
    out: &mut Vec<Line>,
) {
    let key_width = columns.iter().map(|c| c.width()).max().unwrap_or(0).min(24);
    let value_width = width.saturating_sub(indent + key_width + 2).max(16);
    for (i, row) in rows.iter().enumerate() {
        if i > 0 {
            out.push(Vec::new());
        }
        for column in columns {
            if let Some(value) = row.get(*column).filter(|v| has_value(v)) {
                pair(
                    column,
                    &compact(value),
                    tone_of(value),
                    (indent, key_width, value_width),
                    out,
                );
            }
        }
    }
}

/// Writes the rows as a table, or answers false, writing nothing, when the width would
/// cut them past reading.
fn table(
    rows: &[&Map<String, Value>],
    columns: &[&str],
    indent: usize,
    width: usize,
    out: &mut Vec<Line>,
) -> bool {
    let limited = width != NO_LIMIT;
    let cells: Vec<Vec<(String, Tone)>> = rows
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|c| match row.get(*c) {
                    None | Some(Value::Null) => ("-".to_string(), Tone::Muted),
                    Some(v) if limited => (compact(v), Tone::Plain),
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
                .min(if limited { usize::MAX } else { UNLIMITED_CELL })
        })
        .collect();
    let gap = 2;
    let available = width.saturating_sub(indent);
    let total = |w: &[usize]| w.iter().sum::<usize>() + gap * w.len().saturating_sub(1);
    if total(&widths) > available {
        let floors: Vec<usize> = columns
            .iter()
            .enumerate()
            .map(|(i, c)| {
                cells
                    .iter()
                    .map(|row| match row[i].0.as_str() {
                        text if text.contains(' ') => text.width().min(TEXT_FLOOR),
                        whole => whole.width(),
                    })
                    .chain(std::iter::once(c.width().min(HEADER_FLOOR)))
                    .max()
                    .unwrap_or(1)
            })
            .collect();
        if total(&floors) > available {
            return false;
        }
        while total(&widths) > available {
            let (widest, _) = widths
                .iter()
                .enumerate()
                .filter(|(i, w)| **w > floors[*i])
                .max_by_key(|(_, w)| **w)
                .expect("the floors fit, so a column is wider than its own");
            widths[widest] -= 1;
        }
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
    true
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

/// A value on one line for a reader: people as their names, any other nested value as
/// what it holds (`2024 3, 2025 5`). `--json` has it as it came.
pub fn compact(value: &Value) -> String {
    match value {
        Value::Array(items) if !items.is_empty() => {
            let parts: Vec<String> = items.iter().map(compact_item).collect();
            parts.join(", ")
        }
        Value::Object(map) if !map.is_empty() => {
            if is_person(map) {
                return person_label(value).unwrap_or_default();
            }
            let pairs: Vec<String> = map
                .iter()
                .filter(|(_, v)| has_value(v))
                .map(|(key, v)| format!("{key} {}", nested(v)))
                .collect();
            pairs.join(", ")
        }
        other => cell_text(other),
    }
}

/// One of a list: its rows are alike, so their keys are not repeated, but for a yes or no,
/// which says nothing without its key.
fn compact_item(item: &Value) -> String {
    match item {
        Value::Object(map) if !map.is_empty() && !is_person(map) => {
            let values: Vec<String> = map
                .iter()
                .filter(|(_, v)| has_value(v))
                .map(|(key, v)| match v {
                    Value::Bool(_) => format!("{key} {v}"),
                    _ => nested(v),
                })
                .collect();
            values.join(" ")
        }
        _ => nested(item),
    }
}

/// A value inside another one: in brackets when it holds values of its own.
fn nested(value: &Value) -> String {
    match value {
        Value::Object(map) if is_person(map) => compact(value),
        Value::Array(items) if !items.is_empty() => format!("({})", compact(value)),
        Value::Object(map) if !map.is_empty() => format!("({})", compact(value)),
        _ => cell_text(value),
    }
}

/// Whether an object is one of the people the operations answer with: a name, with the
/// member it is or the generation. A track or a tag has a name too, but neither of these.
fn is_person(map: &Map<String, Value>) -> bool {
    map.get("name").is_some_and(Value::is_string)
        && (map.contains_key("member_id") || map.contains_key("generation"))
}

/// Someone as `이름(8기)`, or the name alone where the answer has no generation.
pub fn person_label(value: &Value) -> Option<String> {
    let name = value.get("name")?.as_str()?;
    Some(match value.get("generation").and_then(Value::as_str) {
        Some(generation) => format!("{name}({generation})"),
        None => name.to_string(),
    })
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

    const ID: &str = "00000000-0000-4000-8000-000000000001";
    const WIDTHS: [usize; 3] = [80, 100, 160];

    /// Papers in the order the database answers keys in, one with fewer links.
    fn papers() -> Value {
        let authors = json!([
            { "name": "홍길동", "member_id": ID, "author_position": "1*" },
            { "name": "김철수", "member_id": ID, "author_position": "3" }
        ]);
        json!({ "count": 2, "papers": [
            {
                "id": ID, "title": "Efficient Diffusion for Korean Text with Shared Attention",
                "venue": "CVPR 2026 Highlight", "members": authors, "summary": null, "note": "",
                "arxiv_url": "https://arxiv.org/abs/2608.00000",
                "github_url": "https://github.com/example/efficient-diffusion",
                "people_count": 5, "published_on": "2026-08-20"
            },
            {
                "id": ID, "title": "한국어 그래프 모델", "venue": "EMNLP 2025", "members": authors,
                "summary": null, "note": "", "arxiv_url": "https://arxiv.org/abs/2508.00000",
                "github_url": null, "people_count": 2, "published_on": "2025"
            }
        ] })
    }

    fn within(lines: &[String], width: usize) {
        for line in lines {
            assert!(line.width() <= width, "{} > {width}: {line}", line.width());
        }
    }

    #[test]
    fn rows_too_wide_to_read_as_a_table_are_blocks_with_whole_values() {
        for width in WIDTHS {
            let text = text(&render(&papers(), width));
            within(&text, width);
            assert_eq!(
                text[2..],
                [
                    "papers 2건",
                    "  id            00000000-0000-4000-8000-000000000001",
                    "  title         Efficient Diffusion for Korean Text with Shared Attention",
                    "  venue         CVPR 2026 Highlight",
                    "  members       홍길동, 김철수",
                    "  arxiv_url     https://arxiv.org/abs/2608.00000",
                    "  github_url    https://github.com/example/efficient-diffusion",
                    "  people_count  5",
                    "  published_on  2026-08-20",
                    "",
                    "  id            00000000-0000-4000-8000-000000000001",
                    "  title         한국어 그래프 모델",
                    "  venue         EMNLP 2025",
                    "  members       홍길동, 김철수",
                    "  arxiv_url     https://arxiv.org/abs/2508.00000",
                    "  people_count  2",
                    "  published_on  2025",
                ],
                "{width}"
            );
        }
    }

    #[test]
    fn a_table_leaves_out_empty_columns_and_cuts_text_but_never_an_id() {
        let rows = json!([
            { "id": ID, "title": "가나다라 경진대회에서 받은 아주 긴 이름의 최우수상", "note": null,
              "venue": "", "members": [{ "name": "홍길동", "member_id": ID }], "held_on": "2026-10-19" },
            { "id": ID, "title": "AI Contest 2등", "note": null,
              "venue": "", "members": [{ "name": "이영희", "generation": "8기" }], "held_on": "2024" }
        ]);
        for width in WIDTHS {
            let text = text(&render(&rows, width));
            within(&text, width);
            let all = text.join("\n");
            assert!(!all.contains("note") && !all.contains("venue"), "{all}");
            assert_eq!(all.matches(ID).count(), 2, "{all}");
            assert!(
                all.contains("이영희(8기)") && all.contains("2026-10-19"),
                "{all}"
            );
            assert_eq!(text[1].starts_with("──"), width >= 100, "{all}");
            assert!(text[text.len() - 1] == "2건", "{all}");
            assert_eq!(all.contains('…'), width == 100, "{all}");
            if width >= 100 {
                // The dates start in one column, whatever the widths of the Korean before.
                let at = |line: &str, what: &str| line[..line.find(what).unwrap()].width();
                assert_eq!(at(&text[0], "held_on"), at(&text[2], "2026-10-19"), "{all}");
                assert_eq!(at(&text[2], "2026-10-19"), at(&text[3], "2024"), "{all}");
                assert!(text[1].width() <= width, "{all}");
            }
        }
    }

    #[test]
    fn a_narrow_table_is_the_same_at_every_width() {
        let rows = json!([{ "name": "LLM", "projects": 12 }, { "name": "비전", "projects": 3 }]);
        for width in WIDTHS {
            assert_eq!(
                text(&render(&rows, width)),
                [
                    "name  projects",
                    "──────────────",
                    "LLM         12",
                    "비전         3",
                    "2건"
                ]
            );
        }
    }

    #[test]
    fn nested_values_in_a_cell_are_compact() {
        for (value, shown) in [
            (
                json!([{ "year": 2024, "count": 3 }, { "year": 2025, "count": 5 }]),
                "2024 3, 2025 5",
            ),
            (json!({ "present": 20, "late": 2 }), "present 20, late 2"),
            (
                json!([{ "title": "발표", "speakers": [{ "name": "홍길동", "member_id": ID }], "done": false }]),
                "발표 (홍길동) done false",
            ),
            (
                json!({ "name": "김철수", "generation": "8기" }),
                "김철수(8기)",
            ),
            // A name alone does not make a person: what else it holds is shown.
            (json!([{ "name": "자유 트랙", "teams": 4 }]), "자유 트랙 4"),
            (json!([]), "(없음)"),
        ] {
            assert_eq!(compact(&value), shown);
        }
    }

    #[test]
    fn output_without_a_limit_keeps_every_column_and_value() {
        let answer = papers();
        let text = text(&render(&answer, NO_LIMIT));
        for column in answer["papers"][0].as_object().unwrap().keys() {
            assert!(text[3].contains(column.as_str()), "{column}");
        }
        assert_eq!(text.len(), 7);
        assert!(
            text[5].contains(r#"[{"name":"홍길동","member_id":"#),
            "{}",
            text[5]
        );
    }

    #[test]
    fn wraps_korean_by_width() {
        assert_eq!(wrap("가나다라 마바사", 8), ["가나다라", "마바사"]);
    }
}
