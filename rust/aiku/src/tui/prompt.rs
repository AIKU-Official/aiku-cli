//! The command line at the bottom of the screen: what is typed, the cursor, earlier
//! lines, and the completions for the word being typed. A line is the same words as
//! after `aiku` in a shell, so typing `seasons resolve --season 26-1` here does what
//! `aiku seasons resolve --season 26-1` does there; a leading `aiku` is allowed too.

use crate::catalog::Catalog;
use crate::cli::{self, Node};
use crate::schema::{self, Field, Kind};

/// Words the line understands besides the operations, with what they do.
pub const LINE_WORDS: [(&str, &str); 6] = [
    ("help", "이 입력창을 쓰는 법"),
    ("whoami", "로그인한 회원"),
    ("clear", "결과를 지웁니다"),
    ("login", "다시 로그인합니다"),
    ("logout", "로그아웃합니다"),
    ("quit", "끝냅니다"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuggestionKind {
    /// An area or sub with more words under it.
    Group,
    Op,
    LineWord,
    Flag,
    Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub text: String,
    pub note: String,
    pub kind: SuggestionKind,
    /// Shown greyed: an operation this member may not run.
    pub dim: bool,
}

/// The completions for the word under the cursor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Completion {
    /// Byte offset in the text where the word being completed starts.
    pub start: usize,
    pub word: String,
    pub items: Vec<Suggestion>,
    /// What a free value expects, when there is nothing to pick from.
    pub hint: Option<String>,
}

impl Completion {
    /// Whether Enter should take a completion rather than run the line: the person
    /// picked one with ↑↓, or the word is unfinished, or it names an area with more
    /// words to come.
    pub fn takes_enter(&self, picking: bool) -> bool {
        if self.items.is_empty() {
            return false;
        }
        if picking {
            return true;
        }
        match self.items.iter().find(|s| s.text == self.word) {
            Some(exact) => exact.kind == SuggestionKind::Group,
            None => !self.word.is_empty(),
        }
    }
}

#[derive(Debug, Default)]
pub struct Prompt {
    pub text: String,
    /// The cursor as a char index into `text`.
    pub cursor: usize,
    history: Vec<String>,
    /// Which earlier line ↑↓ is showing, and the line being typed before that.
    browsing: Option<usize>,
    draft: String,
    /// The highlighted completion.
    pub highlight: usize,
    /// The person moved through the completions with ↑↓, so Enter takes one.
    pub picking: bool,
    /// Esc put the completions away until the text changes.
    pub hidden: bool,
}

impl Prompt {
    fn byte_at(&self, chars: usize) -> usize {
        self.text
            .char_indices()
            .nth(chars)
            .map_or(self.text.len(), |(i, _)| i)
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }

    /// The text before the cursor, which is what is being completed.
    pub fn before_cursor(&self) -> &str {
        &self.text[..self.byte_at(self.cursor)]
    }

    fn changed(&mut self) {
        self.highlight = 0;
        self.picking = false;
        self.hidden = false;
        self.browsing = None;
    }

    pub fn insert(&mut self, ch: char) {
        let at = self.byte_at(self.cursor);
        self.text.insert(at, ch);
        self.cursor += 1;
        self.changed();
    }

    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let at = self.byte_at(self.cursor - 1);
        self.text.remove(at);
        self.cursor -= 1;
        self.changed();
    }

    pub fn delete(&mut self) {
        if self.cursor < self.len() {
            let at = self.byte_at(self.cursor);
            self.text.remove(at);
            self.changed();
        }
    }

    /// Ctrl+W: the word before the cursor and the spaces after it.
    pub fn delete_word(&mut self) {
        let before: Vec<char> = self.before_cursor().chars().collect();
        let mut start = before.len();
        while start > 0 && before[start - 1] == ' ' {
            start -= 1;
        }
        while start > 0 && before[start - 1] != ' ' {
            start -= 1;
        }
        let (from, to) = (self.byte_at(start), self.byte_at(self.cursor));
        self.text.replace_range(from..to, "");
        self.cursor = start;
        self.changed();
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.changed();
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.len());
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.len();
    }

    /// Puts a line in, with the cursor at its end.
    pub fn set(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = self.len();
        self.changed();
    }

    /// Takes the line to run and keeps it for ↑.
    pub fn take(&mut self) -> String {
        let line = std::mem::take(&mut self.text);
        self.cursor = 0;
        self.changed();
        let kept = line.trim();
        if !kept.is_empty() && self.history.last().map(String::as_str) != Some(kept) {
            self.history.push(kept.to_string());
        }
        line
    }

    /// ↑: the line before the one shown.
    pub fn older(&mut self) {
        if self.history.is_empty() {
            return;
        }
        let next = match self.browsing {
            None => {
                self.draft = self.text.clone();
                self.history.len() - 1
            }
            Some(0) => 0,
            Some(i) => i - 1,
        };
        self.show_history(Some(next));
    }

    /// ↓: back towards the line being typed.
    pub fn newer(&mut self) {
        match self.browsing {
            None => {}
            Some(i) if i + 1 < self.history.len() => self.show_history(Some(i + 1)),
            Some(_) => self.show_history(None),
        }
    }

    fn show_history(&mut self, at: Option<usize>) {
        self.text = match at {
            Some(i) => self.history[i].clone(),
            None => std::mem::take(&mut self.draft),
        };
        self.cursor = self.len();
        self.highlight = 0;
        self.picking = false;
        self.hidden = true;
        self.browsing = at;
    }

    /// Replaces the word being completed with a suggestion and a space.
    pub fn accept(&mut self, completion: &Completion, index: usize) {
        let Some(item) = completion.items.get(index) else {
            return;
        };
        let end = self.byte_at(self.cursor);
        let after = self.text[end..].trim_start().to_string();
        let mut text = self.text[..completion.start].to_string();
        text.push_str(&item.text);
        text.push(' ');
        let cursor = text.chars().count();
        text.push_str(&after);
        self.text = text;
        self.cursor = cursor;
        self.changed();
    }
}

/// Splits a line into words as a shell would for these commands: spaces separate,
/// '…' and "…" keep spaces, and a backslash keeps the next character.
pub fn split(line: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut quote: Option<char> = None;
    let mut chars = line.chars();
    while let Some(ch) = chars.next() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some('\''), c) => word.push(c),
            (_, '\\') => {
                if let Some(next) = chars.next() {
                    word.push(next);
                    in_word = true;
                }
            }
            (Some(_), c) => word.push(c),
            (None, '\'' | '"') => {
                quote = Some(ch);
                in_word = true;
            }
            (None, c) if c.is_whitespace() => {
                if in_word {
                    words.push(std::mem::take(&mut word));
                    in_word = false;
                }
            }
            (None, c) => {
                word.push(c);
                in_word = true;
            }
        }
    }
    if quote.is_some() {
        return Err("따옴표가 닫히지 않았습니다.".into());
    }
    if in_word {
        words.push(word);
    }
    Ok(words)
}

fn group_note(node: &Node, catalog: &Catalog) -> (String, bool) {
    let ops = node.ops();
    let allowed = ops
        .iter()
        .filter(|i| catalog.operations[**i].allowed)
        .count();
    match node.op {
        Some(index) if node.children.is_empty() => {
            let op = &catalog.operations[index];
            (op.summary.clone(), !op.allowed)
        }
        _ => (format!("명령 {}개", ops.len()), allowed == 0),
    }
}

fn word_items(nodes: &[Node], catalog: &Catalog, word: &str) -> Vec<Suggestion> {
    nodes
        .iter()
        .filter(|n| n.word.starts_with(word))
        .map(|n| {
            let (note, dim) = group_note(n, catalog);
            Suggestion {
                text: n.word.clone(),
                note,
                kind: if n.children.is_empty() {
                    SuggestionKind::Op
                } else {
                    SuggestionKind::Group
                },
                dim,
            }
        })
        .collect()
}

fn field_note(field: &Field) -> String {
    let mut note = field.type_label();
    if field.required {
        note.push_str(" · 필수");
    }
    if let Some(description) = &field.description {
        note.push_str(" · ");
        note.push_str(description);
    }
    note
}

/// The completions for the text before the cursor.
pub fn complete(catalog: &Catalog, tree: &[Node], before: &str) -> Completion {
    let start = before.rfind(char::is_whitespace).map_or(0, |i| {
        i + before[i..].chars().next().map_or(1, char::len_utf8)
    });
    let word = before[start..].to_string();
    let mut done: Vec<&str> = before[..start].split_whitespace().collect();
    if done.first() == Some(&"aiku") {
        done.remove(0);
    }
    let mut out = Completion {
        start,
        word: word.clone(),
        ..Completion::default()
    };

    let mut level = tree;
    let mut node: Option<&Node> = None;
    let mut i = 0;
    while i < done.len() && !done[i].starts_with('-') {
        match level.iter().find(|n| n.word == done[i]) {
            Some(n) => {
                node = Some(n);
                level = &n.children;
                i += 1;
            }
            None => return out,
        }
    }
    let rest = &done[i..];

    let Some(node) = node else {
        // The first word: an area or one of the line's own words.
        if rest.is_empty() && !word.starts_with('-') {
            out.items = word_items(tree, catalog, &word);
            out.items
                .extend(LINE_WORDS.iter().filter(|(w, _)| w.starts_with(&word)).map(
                    |(w, note)| Suggestion {
                        text: w.to_string(),
                        note: note.to_string(),
                        kind: SuggestionKind::LineWord,
                        dim: false,
                    },
                ));
        }
        return out;
    };

    if rest.is_empty() && !word.starts_with('-') && !node.children.is_empty() {
        out.items = word_items(&node.children, catalog, &word);
        return out;
    }
    let Some(index) = node.op else {
        return out;
    };
    let fields = schema::fields(&catalog.operations[index].input);
    let flag_of = |field: &Field| format!("--{}", cli::flag_of(field));

    // The value of the flag just before, unless a new flag is being typed.
    if let Some(last) = rest.last().filter(|_| !word.starts_with('-')) {
        if let Some(field) = fields.iter().find(|f| flag_of(f) == *last) {
            if field.kind != Kind::Boolean {
                if field.choices.is_empty() {
                    out.hint = Some(format!("{last}  {}", field_note(field)));
                } else {
                    out.items = field
                        .choices
                        .iter()
                        .filter(|c| c.starts_with(&word))
                        .map(|c| Suggestion {
                            text: c.clone(),
                            note: String::new(),
                            kind: SuggestionKind::Value,
                            dim: false,
                        })
                        .collect();
                }
                return out;
            }
        }
    }
    if word.is_empty() || word.starts_with('-') {
        out.items = fields
            .iter()
            .filter(|f| {
                let flag = flag_of(f);
                flag.starts_with(&word) && (f.is_array() || !rest.contains(&flag.as_str()))
            })
            .map(|f| Suggestion {
                text: flag_of(f),
                note: field_note(f),
                kind: SuggestionKind::Flag,
                dim: false,
            })
            .collect();
    }
    out
}

/// The values a line gave for an operation's fields, `--flag value` or `--flag=value`,
/// to fill its form with when the line could not run as it was.
pub fn given_values(fields: &[Field], words: &[String]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let word = &words[i];
        let (flag, inline) = match word.split_once('=') {
            Some((flag, value)) => (flag, Some(value.to_string())),
            None => (word.as_str(), None),
        };
        if let Some(field) = fields
            .iter()
            .find(|f| format!("--{}", cli::flag_of(f)) == flag)
        {
            let value = match inline {
                Some(value) => Some(value),
                None if field.kind == Kind::Boolean => Some("true".into()),
                None => {
                    i += 1;
                    words.get(i).cloned()
                }
            };
            if let Some(value) = value {
                match out.iter_mut().find(|(name, _)| *name == field.name) {
                    Some((_, existing)) if field.is_array() => {
                        existing.push_str(", ");
                        existing.push_str(&value);
                    }
                    Some((_, existing)) => *existing = value,
                    None => out.push((field.name.clone(), value)),
                }
            }
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn catalog() -> Catalog {
        Catalog::parse(json!({
            "actor": { "id": "m-1", "name": "홍길동", "generation": "7기", "level": "member" },
            "operations": [
                {
                    "name": "seasons.resolve", "command": ["seasons", "resolve"],
                    "summary": "시즌의 기간", "risk": "read", "allowed": true,
                    "input": { "type": "object", "properties": {
                        "season": { "type": "string", "description": "시즌" } } }
                },
                {
                    "name": "attendance.set", "command": ["attendance", "set"],
                    "summary": "출석을 적습니다", "risk": "write", "allowed": false,
                    "input": { "type": "object", "required": ["status"], "properties": {
                        "status": { "type": "string", "enum": ["출석", "지각", "결석"] },
                        "late": { "type": "boolean" } } }
                }
            ]
        }))
        .unwrap()
    }

    fn texts(completion: &Completion) -> Vec<&str> {
        completion.items.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn completes_areas_actions_flags_and_choices() {
        let catalog = catalog();
        let tree = cli::tree(&catalog);
        let c = complete(&catalog, &tree, "se");
        assert_eq!(texts(&c), ["seasons"]);
        assert!(c.takes_enter(false));
        let c = complete(&catalog, &tree, "");
        assert!(texts(&c).contains(&"attendance") && texts(&c).contains(&"quit"));
        let c = complete(&catalog, &tree, "aiku seasons ");
        assert_eq!(texts(&c), ["resolve"]);
        let c = complete(&catalog, &tree, "seasons resolve ");
        assert_eq!(texts(&c), ["--season"]);
        let c = complete(&catalog, &tree, "seasons resolve --season ");
        assert!(c.items.is_empty());
        assert!(c.hint.as_deref().unwrap().starts_with("--season"));
        let c = complete(&catalog, &tree, "attendance set --status 지");
        assert_eq!(texts(&c), ["지각"]);
        let c = complete(&catalog, &tree, "attendance set --status 지각 --");
        assert_eq!(texts(&c), ["--late"]);
        // A forbidden operation is offered, greyed.
        let c = complete(&catalog, &tree, "attendance ");
        assert!(c.items[0].dim);
        // An area typed in full takes Enter to go on; a full action runs.
        assert!(complete(&catalog, &tree, "seasons").takes_enter(false));
        assert!(!complete(&catalog, &tree, "seasons resolve").takes_enter(false));
        assert!(complete(&catalog, &tree, "nothing ").items.is_empty());
    }

    #[test]
    fn accepting_replaces_the_word() {
        let catalog = catalog();
        let tree = cli::tree(&catalog);
        let mut prompt = Prompt::default();
        prompt.set("seasons re");
        let c = complete(&catalog, &tree, prompt.before_cursor());
        prompt.accept(&c, 0);
        assert_eq!(prompt.text, "seasons resolve ");
        assert_eq!(prompt.cursor, prompt.text.chars().count());
    }

    #[test]
    fn editing_and_history() {
        let mut prompt = Prompt::default();
        for ch in "시즌 확인".chars() {
            prompt.insert(ch);
        }
        prompt.left();
        prompt.left();
        prompt.backspace();
        assert_eq!(prompt.text, "시즌확인");
        prompt.end();
        prompt.delete_word();
        assert_eq!(prompt.text, "");
        prompt.set("seasons resolve");
        assert_eq!(prompt.take(), "seasons resolve");
        prompt.set("members find");
        prompt.take();
        prompt.insert('x');
        prompt.older();
        assert_eq!(prompt.text, "members find");
        prompt.older();
        assert_eq!(prompt.text, "seasons resolve");
        prompt.newer();
        prompt.newer();
        assert_eq!(prompt.text, "x");
    }

    #[test]
    fn splits_like_a_shell() {
        assert_eq!(
            split(r#"members find --query "홍 길동" --x 'a b' c\ d"#).unwrap(),
            ["members", "find", "--query", "홍 길동", "--x", "a b", "c d"]
        );
        assert!(split("a \"b").is_err());
        assert_eq!(split("  ").unwrap(), Vec::<String>::new());
    }

    #[test]
    fn values_given_on_the_line() {
        let fields = schema::fields(&catalog().operations[1].input);
        let words: Vec<String> = ["attendance", "set", "--late", "--status=지각"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut given = given_values(&fields, &words);
        given.sort();
        assert_eq!(
            given,
            [
                ("late".to_string(), "true".to_string()),
                ("status".to_string(), "지각".to_string())
            ]
        );
    }
}
