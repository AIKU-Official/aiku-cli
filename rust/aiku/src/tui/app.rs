//! The TUI's state and keys: the command line at the bottom (where the screen starts),
//! the command menu (areas, then actions) with a filter, the form for an operation's
//! arguments, the confirmation of a write and the result.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;

use clap::error::ErrorKind;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::widgets::ListState;
use serde_json::Value;

use crate::catalog::{Catalog, Operation};
use crate::cli::{self, Node};
use crate::error::Failure;
use crate::schema::{self, Field};

use super::prompt::{self, Completion, Prompt};
use super::theme::Theme;

/// What `help` on the command line says.
const LINE_HELP: &str = "Enter 실행 · Tab 자동 완성 · ↑↓ 이전 명령 · Esc 목록 · Ctrl+C 종료";

/// Typed in a form for an empty value, as in a shell; a row left blank is not sent.
const EMPTY: &str = "\"\"";

/// Runs one operation; the TUI calls it on a worker thread.
pub type Executor = Arc<dyn Fn(&str, &Value) -> Result<Value, Failure> + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    /// The command line at the bottom.
    Prompt,
    Menu,
    Search,
    Pane,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Detail,
    Form,
    Result,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Quit,
    Login,
    Logout,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    Group {
        key: String,
        depth: usize,
        word: String,
        count: usize,
        open: bool,
    },
    Op {
        index: usize,
        depth: usize,
        word: String,
    },
}

impl Row {
    pub fn depth(&self) -> usize {
        match self {
            Row::Group { depth, .. } | Row::Op { depth, .. } => *depth,
        }
    }
}

pub struct FormState {
    pub op: usize,
    pub fields: Vec<Field>,
    pub values: Vec<String>,
    pub errors: Vec<Option<String>>,
    /// 0..fields.len() is a field; fields.len() is the run button.
    pub cursor: usize,
}

impl FormState {
    fn new(op: usize, operation: &Operation) -> Self {
        let fields = operation.fields();
        let n = fields.len();
        FormState {
            op,
            fields,
            values: vec![String::new(); n],
            errors: vec![None; n],
            cursor: 0,
        }
    }

    pub fn on_button(&self) -> bool {
        self.cursor == self.fields.len()
    }

    /// The choices a field cycles through with ←/→: unset first unless it is required.
    fn cycle(&self, i: usize) -> Option<Vec<String>> {
        let field = &self.fields[i];
        let mut options = field.options();
        if options.is_empty() {
            return None;
        }
        if !field.required {
            options.insert(0, String::new());
        }
        Some(options)
    }

    /// The arguments object, or the first problem marked on its field.
    pub fn collect(&mut self) -> Option<Value> {
        let mut values = Vec::new();
        let mut ok = true;
        for (i, field) in self.fields.iter().enumerate() {
            let raw = self.values[i].trim();
            self.errors[i] = None;
            if raw.is_empty() {
                if field.required {
                    self.errors[i] = Some("필수 인자입니다".into());
                    ok = false;
                }
                continue;
            }
            let raw = if raw == EMPTY { "" } else { raw };
            let parsed = if field.is_array() {
                field.parse_list(raw).map(Value::Array)
            } else {
                field.parse(raw)
            };
            match parsed {
                Ok(value) => values.push((field.name.clone(), value)),
                Err(err) => {
                    self.errors[i] = Some(err);
                    ok = false;
                }
            }
        }
        if !ok {
            if let Some(first) = self.errors.iter().position(Option::is_some) {
                self.cursor = first;
            }
            return None;
        }
        Some(schema::args_object(values))
    }
}

pub struct ResultState {
    pub op: usize,
    pub args: Value,
    pub outcome: Result<Value, Failure>,
    pub scroll: u16,
    pub raw: bool,
}

pub struct Running {
    pub op: usize,
    pub args: Value,
    /// A dry run whose answer is the plan to confirm, not a result.
    planning: bool,
    receiver: Receiver<Result<Value, Failure>>,
    /// Started from the command line, which keeps the focus while the result shows.
    from_prompt: bool,
}

impl Running {
    pub fn label(&self) -> &'static str {
        if self.planning {
            "미리보기 조회 중…"
        } else {
            "실행 중…"
        }
    }
}

/// A write waiting for its yes.
pub struct Confirm {
    pub op: usize,
    pub args: Value,
    /// What the database said it would do; none when the operation has no dry run.
    pub plan: Option<Value>,
    pub scroll: u16,
    from_prompt: bool,
}

pub struct App {
    pub catalog: Option<Catalog>,
    pub theme: Theme,
    /// The gateway when it is not aiku.kr, e.g. `localhost:3000`.
    pub base_label: Option<String>,
    executor: Option<Executor>,
    tree: Vec<Node>,
    closed: HashSet<String>,
    pub rows: Vec<Row>,
    pub menu: ListState,
    pub search: String,
    pub focus: Focus,
    pub pane: Pane,
    forms: HashMap<usize, FormState>,
    pub result: Option<ResultState>,
    pub confirm: Option<Confirm>,
    pub prompt: Prompt,
    pub running: Option<Running>,
    /// A short message in the status bar, and whether it is an error.
    pub status: Option<(String, bool)>,
    pub tick: usize,
    pub exit: Option<Exit>,
}

impl App {
    pub fn new(catalog: Option<Catalog>, theme: Theme, executor: Option<Executor>) -> Self {
        let tree = catalog.as_ref().map(cli::tree).unwrap_or_default();
        let mut app = App {
            catalog,
            theme,
            base_label: cli::custom_base(),
            executor,
            tree,
            closed: HashSet::new(),
            rows: Vec::new(),
            menu: ListState::default(),
            search: String::new(),
            focus: Focus::Menu,
            pane: Pane::Detail,
            forms: HashMap::new(),
            result: None,
            confirm: None,
            prompt: Prompt::default(),
            running: None,
            status: None,
            tick: 0,
            exit: None,
        };
        app.rebuild();
        if app.signed_in() {
            app.focus = Focus::Prompt;
        }
        // Start on the first operation rather than its area.
        let first = app.rows.iter().position(|r| matches!(r, Row::Op { .. }));
        app.menu
            .select(first.or(Some(0)).filter(|_| !app.rows.is_empty()));
        app
    }

    pub fn signed_in(&self) -> bool {
        self.catalog.is_some()
    }

    pub fn op(&self, index: usize) -> Option<&Operation> {
        self.catalog.as_ref()?.operations.get(index)
    }

    pub fn selected(&self) -> Option<&Row> {
        self.rows.get(self.menu.selected()?)
    }

    pub fn selected_op(&self) -> Option<usize> {
        match self.selected()? {
            Row::Op { index, .. } => Some(*index),
            Row::Group { .. } => None,
        }
    }

    pub fn form(&self) -> Option<&FormState> {
        self.forms.get(&self.selected_op()?)
    }

    /// Whether an operation matches the filter: its words, name, summary, or the
    /// requests it answers.
    fn matches(&self, op: &Operation) -> bool {
        if self.search.trim().is_empty() {
            return true;
        }
        let needle = self.search.trim().to_lowercase();
        let haystack = format!(
            "{} {} {} {}",
            op.words(),
            op.name,
            op.summary,
            op.requests.join(" ")
        )
        .to_lowercase();
        needle.split_whitespace().all(|w| haystack.contains(w))
    }

    fn rebuild(&mut self) {
        let mut rows = Vec::new();
        let filtering = !self.search.trim().is_empty();
        let tree = std::mem::take(&mut self.tree);
        for node in &tree {
            self.push_rows(node, 0, "", filtering, &mut rows);
        }
        self.tree = tree;
        self.rows = rows;
        let max = self.rows.len().saturating_sub(1);
        if self.rows.is_empty() {
            self.menu.select(None);
        } else if self.menu.selected().is_none_or(|s| s > max) {
            self.menu
                .select(Some(max.min(self.menu.selected().unwrap_or(0))));
        }
    }

    fn push_rows(
        &self,
        node: &Node,
        depth: usize,
        parent: &str,
        filtering: bool,
        rows: &mut Vec<Row>,
    ) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        let key = if parent.is_empty() {
            node.word.clone()
        } else {
            format!("{parent} {}", node.word)
        };
        let ops: Vec<usize> = node
            .ops()
            .into_iter()
            .filter(|i| self.matches(&catalog.operations[*i]))
            .collect();
        if ops.is_empty() {
            return;
        }
        if node.children.is_empty() {
            if let Some(index) = node.op {
                rows.push(Row::Op {
                    index,
                    depth,
                    word: node.word.clone(),
                });
            }
            return;
        }
        let open = filtering || !self.closed.contains(&key);
        rows.push(Row::Group {
            key: key.clone(),
            depth,
            word: node.word.clone(),
            count: ops.len(),
            open,
        });
        if !open {
            return;
        }
        if let Some(index) = node.op.filter(|i| ops.contains(i)) {
            rows.push(Row::Op {
                index,
                depth: depth + 1,
                word: "(바로 실행)".into(),
            });
        }
        for child in &node.children {
            self.push_rows(child, depth + 1, &key, filtering, rows);
        }
    }

    fn select(&mut self, index: usize) {
        if self.rows.is_empty() {
            return;
        }
        let index = index.min(self.rows.len() - 1);
        if self.menu.selected() != Some(index) {
            self.menu.select(Some(index));
            self.pane = Pane::Detail;
            self.status = None;
        }
    }

    fn move_by(&mut self, delta: isize) {
        let current = self.menu.selected().unwrap_or(0) as isize;
        let next = (current + delta).clamp(0, self.rows.len() as isize - 1);
        self.select(next.max(0) as usize);
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            // A line being typed is cleared first, as in a shell.
            if self.focus == Focus::Prompt && !self.prompt.text.is_empty() {
                self.prompt.clear();
            } else {
                self.exit = Some(Exit::Quit);
            }
            return;
        }
        if !self.signed_in() {
            match key.code {
                KeyCode::Enter | KeyCode::Char('l') => self.exit = Some(Exit::Login),
                KeyCode::Char('q') | KeyCode::Esc => self.exit = Some(Exit::Quit),
                _ => {}
            }
            return;
        }
        if self.running.is_some() {
            return;
        }
        if self.confirm.is_some() {
            self.on_confirm_key(key);
            return;
        }
        match self.focus {
            Focus::Prompt => self.on_prompt_key(key),
            Focus::Search => self.on_search_key(key),
            Focus::Menu => self.on_menu_key(key),
            Focus::Pane => match self.pane {
                Pane::Form => self.on_form_key(key),
                Pane::Result => self.on_result_key(key),
                Pane::Detail => self.focus = Focus::Menu,
            },
        }
    }

    fn on_menu_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.move_by(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_by(1),
            KeyCode::PageUp => self.move_by(-10),
            KeyCode::PageDown => self.move_by(10),
            KeyCode::Home | KeyCode::Char('g') => self.select(0),
            KeyCode::End | KeyCode::Char('G') => self.select(usize::MAX),
            KeyCode::Char('/') => {
                self.focus = Focus::Search;
            }
            KeyCode::Left | KeyCode::Char('h') => self.collapse_or_parent(),
            KeyCode::Right | KeyCode::Char('l') => match self.selected().cloned() {
                Some(Row::Group { open: false, .. }) => self.toggle(),
                Some(Row::Op { .. }) => self.open_form(),
                _ => self.move_by(1),
            },
            KeyCode::Enter | KeyCode::Char(' ') => match self.selected() {
                Some(Row::Group { .. }) => self.toggle(),
                Some(Row::Op { .. }) => self.open_form(),
                None => {}
            },
            KeyCode::Tab if self.pane != Pane::Detail => self.focus = Focus::Pane,
            KeyCode::Tab => self.focus = Focus::Prompt,
            KeyCode::Esc if !self.search.is_empty() => {
                self.search.clear();
                self.rebuild();
            }
            KeyCode::Esc => self.focus = Focus::Prompt,
            KeyCode::Char('q') => self.exit = Some(Exit::Quit),
            _ => {}
        }
    }

    fn on_search_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.search.clear();
                self.focus = Focus::Menu;
                self.rebuild();
            }
            KeyCode::Enter | KeyCode::Down | KeyCode::Tab => self.focus = Focus::Menu,
            KeyCode::Backspace => {
                self.search.pop();
                self.after_search();
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.search.clear();
                self.after_search();
            }
            KeyCode::Char(c) => {
                self.search.push(c);
                self.after_search();
            }
            _ => {}
        }
    }

    fn after_search(&mut self) {
        self.rebuild();
        let first = self.rows.iter().position(|r| matches!(r, Row::Op { .. }));
        if let Some(first) = first {
            self.menu.select(Some(first));
        }
        self.pane = Pane::Detail;
    }

    fn toggle(&mut self) {
        if let Some(Row::Group { key, open, .. }) = self.selected().cloned() {
            if self.search.trim().is_empty() {
                if open {
                    self.closed.insert(key);
                } else {
                    self.closed.remove(&key);
                }
                self.rebuild();
            }
        }
    }

    fn collapse_or_parent(&mut self) {
        let Some(index) = self.menu.selected() else {
            return;
        };
        if let Some(Row::Group { open: true, .. }) = self.rows.get(index) {
            self.toggle();
            return;
        }
        let depth = self.rows[index].depth();
        if depth == 0 {
            return;
        }
        if let Some(parent) = (0..index)
            .rev()
            .find(|i| matches!(&self.rows[*i], Row::Group { depth: d, .. } if *d < depth))
        {
            self.select(parent);
        }
    }

    fn open_form(&mut self) {
        let Some(index) = self.selected_op() else {
            return;
        };
        let Some(op) = self.op(index).cloned() else {
            return;
        };
        if !op.allowed {
            self.status = Some((
                "권한 없음: 현재 권한 단계로 실행할 수 없는 명령입니다.".into(),
                true,
            ));
            return;
        }
        if !op.uploads.is_empty() {
            self.status = Some((cli::uploads_note(&op), true));
            return;
        }
        self.forms
            .entry(index)
            .or_insert_with(|| FormState::new(index, &op));
        self.pane = Pane::Form;
        self.focus = Focus::Pane;
        self.status = None;
    }

    fn on_form_key(&mut self, key: KeyEvent) {
        let Some(index) = self.selected_op() else {
            return;
        };
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let Some(form) = self.forms.get_mut(&index) else {
            return;
        };
        let last = form.fields.len();
        match key.code {
            KeyCode::Esc => self.focus = Focus::Menu,
            KeyCode::Up | KeyCode::BackTab => form.cursor = form.cursor.saturating_sub(1),
            KeyCode::Down | KeyCode::Tab => form.cursor = (form.cursor + 1).min(last),
            KeyCode::Char('r') if ctrl => self.submit(),
            KeyCode::F(5) => self.submit(),
            KeyCode::Enter if form.on_button() => self.submit(),
            KeyCode::Enter => form.cursor += 1,
            KeyCode::Left | KeyCode::Right if !form.on_button() => {
                let i = form.cursor;
                if let Some(options) = form.cycle(i) {
                    let at = options.iter().position(|o| *o == form.values[i]);
                    let n = options.len();
                    let next = match (at, key.code) {
                        (None, _) => 0,
                        (Some(a), KeyCode::Right) => (a + 1) % n,
                        (Some(a), _) => (a + n - 1) % n,
                    };
                    form.values[i] = options[next].clone();
                    form.errors[i] = None;
                }
            }
            KeyCode::Char(' ') if !form.on_button() && form.cycle(form.cursor).is_some() => {
                let i = form.cursor;
                let options = form.cycle(i).expect("checked");
                let at = options.iter().position(|o| *o == form.values[i]);
                form.values[i] = options[at.map_or(0, |a| (a + 1) % options.len())].clone();
                form.errors[i] = None;
            }
            KeyCode::Char('u') if ctrl && !form.on_button() => {
                let i = form.cursor;
                form.values[i].clear();
            }
            KeyCode::Backspace if !form.on_button() => {
                let i = form.cursor;
                form.values[i].pop();
                form.errors[i] = None;
            }
            KeyCode::Char(c) if !ctrl && !form.on_button() && form.cycle(form.cursor).is_none() => {
                let i = form.cursor;
                form.values[i].push(c);
                form.errors[i] = None;
            }
            _ => {}
        }
    }

    fn submit(&mut self) {
        let Some(index) = self.selected_op() else {
            return;
        };
        let Some(form) = self.forms.get_mut(&index) else {
            return;
        };
        let Some(args) = form.collect() else {
            self.status = Some(("표시된 항목의 값을 수정해야 합니다.".into(), true));
            return;
        };
        self.request(index, args, false, false);
    }

    /// Runs an operation. What saves something is confirmed first, unless `yes` was given,
    /// as in the shell: the database's own plan is shown when the operation has a dry run,
    /// otherwise the arguments it will send.
    fn request(&mut self, index: usize, args: Value, from_prompt: bool, yes: bool) {
        let Some(op) = self.op(index) else {
            return;
        };
        if yes || !cli::keeps(op, &args) {
            self.start(index, args, from_prompt, false);
        } else if cli::has_dry_run(op) {
            self.start(index, args, from_prompt, true);
        } else {
            self.confirm = Some(Confirm {
                op: index,
                args,
                plan: None,
                scroll: 0,
                from_prompt,
            });
        }
    }

    /// Only `y` runs the write. Enter does not, since it is the key that asked for it, and
    /// neither does a key held down since before the question appeared.
    fn on_confirm_key(&mut self, key: KeyEvent) {
        let Some(Confirm { scroll, .. }) = self.confirm.as_mut() else {
            return;
        };
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => *scroll = scroll.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => *scroll = scroll.saturating_add(1),
            KeyCode::PageUp => *scroll = scroll.saturating_sub(10),
            KeyCode::PageDown | KeyCode::Char(' ') => *scroll = scroll.saturating_add(10),
            _ if key.kind == KeyEventKind::Repeat => {}
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                if let Some(confirm) = self.confirm.take() {
                    self.start(confirm.op, confirm.args, confirm.from_prompt, false);
                }
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc | KeyCode::Char('q') => {
                self.confirm = None;
                self.status = Some(("실행하지 않았습니다.".into(), false));
            }
            _ => {}
        }
    }

    /// Sends the operation from another thread: as it is, or `planning`, as a dry run whose
    /// answer is the plan to confirm.
    fn start(&mut self, index: usize, args: Value, from_prompt: bool, planning: bool) {
        let (Some(executor), Some(op)) = (self.executor.clone(), self.op(index)) else {
            self.status = Some(("실행할 수 없습니다: 로그인이 필요합니다.".into(), true));
            return;
        };
        let name = op.name.clone();
        let (sender, receiver) = mpsc::channel();
        let sent = if planning {
            cli::dry(&args)
        } else {
            args.clone()
        };
        std::thread::spawn(move || {
            let _ = sender.send(executor(&name, &sent));
        });
        self.running = Some(Running {
            op: index,
            args,
            planning,
            receiver,
            from_prompt,
        });
        self.status = None;
    }

    /// Called between key presses: moves the spinner and picks up a finished run.
    pub fn on_tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        let Some(running) = &self.running else {
            return;
        };
        let outcome = match running.receiver.try_recv() {
            Ok(outcome) => outcome,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err(Failure::new(
                crate::error::code::NETWORK,
                "실행이 중단되었습니다.",
            )),
        };
        let running = self.running.take().expect("checked above");
        let outcome = match outcome {
            Ok(plan) if running.planning => {
                self.confirm = Some(Confirm {
                    op: running.op,
                    args: running.args,
                    plan: Some(plan),
                    scroll: 0,
                    from_prompt: running.from_prompt,
                });
                return;
            }
            Err(failure) if !running.planning => Err(match self.op(running.op) {
                Some(op) => cli::may_be_saved(op, &running.args, failure),
                None => failure,
            }),
            outcome => outcome,
        };
        self.finish(running.op, running.args, outcome);
        if running.from_prompt {
            self.focus = Focus::Prompt;
        }
    }

    /// Shows an outcome in the result view.
    pub fn finish(&mut self, op: usize, args: Value, outcome: Result<Value, Failure>) {
        self.status = Some(match &outcome {
            Ok(_) => ("실행했습니다.".into(), false),
            Err(failure) => (format!("{} 오류", failure.code), true),
        });
        self.result = Some(ResultState {
            op,
            args,
            outcome,
            scroll: 0,
            raw: false,
        });
        self.pane = Pane::Result;
        self.focus = Focus::Pane;
    }

    fn on_result_key(&mut self, key: KeyEvent) {
        let Some(result) = self.result.as_mut() else {
            self.pane = Pane::Form;
            return;
        };
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => result.scroll = result.scroll.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => result.scroll = result.scroll.saturating_add(1),
            KeyCode::PageUp => result.scroll = result.scroll.saturating_sub(10),
            KeyCode::PageDown | KeyCode::Char(' ') => {
                result.scroll = result.scroll.saturating_add(10)
            }
            KeyCode::Home | KeyCode::Char('g') => result.scroll = 0,
            KeyCode::Char('r') => {
                result.raw = !result.raw;
                result.scroll = 0;
            }
            KeyCode::Esc | KeyCode::Enter | KeyCode::Backspace => self.pane = Pane::Form,
            KeyCode::Char('q') => self.focus = Focus::Menu,
            _ => {}
        }
    }

    /// The completions for the command line, when it is focused and has text.
    pub fn completion(&self) -> Option<Completion> {
        let catalog = self.catalog.as_ref()?;
        if self.focus != Focus::Prompt || self.prompt.hidden || self.prompt.text.is_empty() {
            return None;
        }
        Some(prompt::complete(
            catalog,
            &self.tree,
            self.prompt.before_cursor(),
        ))
    }

    fn on_prompt_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let completion = self.completion();
        let items = completion.as_ref().map_or(0, |c| c.items.len());
        let prompt = &mut self.prompt;
        match key.code {
            KeyCode::Char('d') if ctrl && prompt.text.is_empty() => self.exit = Some(Exit::Quit),
            KeyCode::Char('u') if ctrl => prompt.clear(),
            KeyCode::Char('w') if ctrl => prompt.delete_word(),
            KeyCode::Char('a') if ctrl => prompt.home(),
            KeyCode::Char('e') if ctrl => prompt.end(),
            KeyCode::Char(c) if !ctrl => prompt.insert(c),
            KeyCode::Backspace => prompt.backspace(),
            KeyCode::Delete => prompt.delete(),
            KeyCode::Left => prompt.left(),
            KeyCode::Right => prompt.right(),
            KeyCode::Home => prompt.home(),
            KeyCode::End => prompt.end(),
            KeyCode::Tab if items > 0 => {
                let at = prompt.highlight.min(items - 1);
                prompt.accept(completion.as_ref().expect("items"), at);
            }
            KeyCode::Tab | KeyCode::BackTab => self.focus = Focus::Menu,
            KeyCode::Up if items > 0 => {
                prompt.highlight = (prompt.highlight + items - 1) % items;
                prompt.picking = true;
            }
            KeyCode::Down if items > 0 => {
                prompt.highlight = (prompt.highlight + 1) % items;
                prompt.picking = true;
            }
            KeyCode::Up => prompt.older(),
            KeyCode::Down => prompt.newer(),
            KeyCode::PageUp | KeyCode::PageDown => {
                if let Some(result) = self.result.as_mut().filter(|_| self.pane == Pane::Result) {
                    result.scroll = if key.code == KeyCode::PageUp {
                        result.scroll.saturating_sub(10)
                    } else {
                        result.scroll.saturating_add(10)
                    };
                }
            }
            KeyCode::Enter => match completion {
                Some(c) if c.takes_enter(prompt.picking) => {
                    let at = prompt.highlight.min(c.items.len() - 1);
                    prompt.accept(&c, at);
                }
                _ => {
                    let line = prompt.take();
                    self.run_line(&line);
                }
            },
            KeyCode::Esc if items > 0 || completion.is_some_and(|c| c.hint.is_some()) => {
                prompt.hidden = true;
            }
            KeyCode::Esc if !prompt.text.is_empty() => prompt.clear(),
            KeyCode::Esc => self.focus = Focus::Menu,
            _ => {}
        }
    }

    /// Runs a line from the command line: the line's own words, or an operation read
    /// with the same parser as `aiku …` in a shell.
    fn run_line(&mut self, line: &str) {
        let mut words = match prompt::split(line) {
            Ok(words) => words,
            Err(message) => {
                self.prompt.set(line);
                self.status = Some((message, true));
                return;
            }
        };
        if words.first().map(String::as_str) == Some("aiku") {
            words.remove(0);
        }
        let Some(first) = words.first().cloned() else {
            return;
        };
        self.status = None;
        match first.as_str() {
            "help" | "?" => {
                self.status = Some((LINE_HELP.into(), false));
                return;
            }
            "quit" | "exit" | "q" => {
                self.exit = Some(Exit::Quit);
                return;
            }
            "login" => {
                self.exit = Some(Exit::Login);
                return;
            }
            "logout" => {
                self.exit = Some(Exit::Logout);
                return;
            }
            "clear" => {
                self.result = None;
                self.pane = Pane::Detail;
                return;
            }
            "whoami" => {
                if let Some(catalog) = &self.catalog {
                    let actor = &catalog.actor;
                    let mut parts = vec![actor.name.clone()];
                    parts.extend(actor.generation.clone());
                    parts.extend(actor.grade_label.clone());
                    parts.extend(actor.positions.iter().cloned());
                    parts.push(format!(
                        "{} 권한",
                        crate::catalog::level_label(&actor.level)
                    ));
                    self.status = Some((parts.join(" · "), false));
                }
                return;
            }
            "completions" => {
                self.status = Some((
                    "셸 자동 완성 스크립트는 터미널에서 aiku completions <shell>로 생성합니다."
                        .into(),
                    false,
                ));
                return;
            }
            _ => {}
        }
        let Some(catalog) = &self.catalog else {
            return;
        };
        let argv = std::iter::once("aiku".to_string()).chain(words.iter().cloned());
        let command_words: Vec<String> = words
            .iter()
            .take_while(|w| !w.starts_with('-'))
            .cloned()
            .collect();
        match cli::build(Some(catalog)).try_get_matches_from(argv) {
            Ok(matches) => {
                let (path, leaf) = cli::command_path(&matches);
                let Some(index) = catalog.operations.iter().position(|op| op.command == path)
                else {
                    return;
                };
                let op = catalog.operations[index].clone();
                let yes = matches.get_flag("yes");
                let args = cli::args_from(leaf, &op);
                self.reveal(&path);
                if !op.allowed {
                    self.status = Some((
                        "권한 없음: 현재 권한 단계로 실행할 수 없는 명령입니다.".into(),
                        true,
                    ));
                    return;
                }
                if !op.uploads.is_empty() {
                    self.prompt.set(line);
                    self.status = Some((cli::uploads_note(&op), true));
                    return;
                }
                match args {
                    Err(failure) => {
                        self.prompt.set(line);
                        self.status = Some((failure.detail, true));
                    }
                    Ok(args) => self.request(index, args, true, yes),
                }
            }
            Err(err) => match err.kind() {
                ErrorKind::DisplayHelp => {
                    self.reveal(&command_words);
                    self.status = Some(("설명을 표시합니다.".into(), false));
                }
                ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
                | ErrorKind::MissingSubcommand => {
                    self.reveal(&command_words);
                    self.prompt.set(&format!("{} ", command_words.join(" ")));
                    self.status = Some((
                        "하위 명령을 지정해야 합니다. Tab으로 선택할 수 있습니다.".into(),
                        false,
                    ));
                }
                ErrorKind::MissingRequiredArgument if self.reveal(&command_words) => {
                    // The form opens with what the line gave, the missing field marked.
                    self.open_form();
                    if let Some(form) = self.selected_op().and_then(|i| self.forms.get_mut(&i)) {
                        for (name, value) in prompt::given_values(&form.fields, &words) {
                            if let Some(i) = form.fields.iter().position(|f| f.name == name) {
                                form.values[i] = if value.is_empty() {
                                    EMPTY.to_string()
                                } else {
                                    value
                                };
                            }
                        }
                        form.collect();
                    }
                    self.status =
                        Some(("누락된 인자를 입력한 후 Enter로 실행합니다.".into(), true));
                }
                _ => {
                    self.prompt.set(line);
                    self.status = Some((cli::usage_failure(&err).detail, true));
                }
            },
        }
    }

    /// Selects the operation or area these words name in the menu, opening its areas
    /// and clearing the filter. Whether it was found.
    fn reveal(&mut self, words: &[String]) -> bool {
        if words.is_empty() {
            return false;
        }
        for depth in 1..words.len() {
            self.closed.remove(&words[..depth].join(" "));
        }
        self.search.clear();
        self.rebuild();
        let key = words.join(" ");
        let found = self.rows.iter().position(|row| match row {
            Row::Op { index, .. } => self.op(*index).is_some_and(|op| op.command == words),
            Row::Group { key: k, .. } => *k == key,
        });
        if let Some(row) = found {
            self.select(row);
            self.pane = Pane::Detail;
        }
        found.is_some()
    }

    /// Types a line into the command line and presses Enter, for tests.
    pub fn type_line(&mut self, line: &str) {
        self.focus = Focus::Prompt;
        self.prompt.set(line);
        self.prompt.hidden = true;
        let text = self.prompt.take();
        self.run_line(&text);
    }

    /// The spinner frame for progress shown on the pressed button.
    pub fn spinner(&self) -> &'static str {
        const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
        FRAMES[self.tick % FRAMES.len()]
    }

    /// Sets the filter as if typed, for tests.
    pub fn set_search(&mut self, text: &str) {
        self.search = text.to_string();
        self.after_search();
    }

    /// Selects an operation by name and opens its form, for tests.
    pub fn open(&mut self, name: &str) -> bool {
        let Some(index) = self
            .catalog
            .as_ref()
            .and_then(|c| c.operations.iter().position(|op| op.name == name))
        else {
            return false;
        };
        let Some(row) = self
            .rows
            .iter()
            .position(|r| matches!(r, Row::Op { index: i, .. } if *i == index))
        else {
            return false;
        };
        self.select(row);
        self.open_form();
        self.pane == Pane::Form
    }

    /// Fills a field of the open form, for tests.
    pub fn fill(&mut self, field: &str, value: &str) {
        if let Some(index) = self.selected_op() {
            if let Some(form) = self.forms.get_mut(&index) {
                if let Some(i) = form.fields.iter().position(|f| f.name == field) {
                    form.values[i] = value.to_string();
                }
            }
        }
    }
}
