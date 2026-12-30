//! The `aiku` command: the sign-in commands, and one command per operation in the
//! catalog, built at runtime with clap's builder API (`aiku <area> [sub] <action>`).

use std::ffi::OsString;
use std::io::Write;

use clap::builder::{PossibleValue, PossibleValuesParser};
use clap::error::{ContextKind, ErrorKind};
use clap::{Arg, ArgAction, ArgMatches, Command};
use serde_json::{Map, Value};
use unicode_width::UnicodeWidthStr;

use crate::auth::{self, LoginOptions};
use crate::catalog::{self, Catalog, Operation, Policy};
use crate::error::{code, Failure};
use crate::render::{self, seg, Tone};
use crate::schema::{self, Field, Kind};
use crate::session::Session;
use crate::{paths, term, tui, upload};

pub const BUILTINS: [&str; 4] = ["login", "logout", "whoami", "completions"];
/// Flags every command has; an argument with one of these names gets `-value` added.
const RESERVED_FLAGS: [&str; 5] = ["help", "version", "json", "yes", "input-json"];
const INPUT_JSON: &str = "input-json";

const TEMPLATE: &str = "{about-with-newline}\n사용법: {usage}\n\n{all-args}{after-help}";

fn help_arg() -> Arg {
    Arg::new("help")
        .short('h')
        .long("help")
        .action(ArgAction::Help)
        .global(true)
        .help("도움말을 출력합니다")
}

fn base(name: impl Into<clap::builder::Str>) -> Command {
    Command::new(name)
        .help_template(TEMPLATE)
        .disable_help_flag(true)
        .disable_version_flag(true)
        .disable_help_subcommand(true)
        .subcommand_help_heading("명령")
        .subcommand_value_name("command")
        .next_help_heading("옵션")
}

/// The whole command tree. Without a catalog only the sign-in commands are there.
pub fn build(catalog: Option<&Catalog>) -> Command {
    let mut root = base("aiku")
        .version(env!("CARGO_PKG_VERSION"))
        .about(format!(
            "AIKU Command Line Interface {}: aiku.kr에 로그인한 회원이 AIKU DB의 연산을 실행합니다.\n인자 없이 `aiku`를 실행하면 전체 화면 인터페이스가 열립니다.",
            env!("CARGO_PKG_VERSION")
        ))
        .override_usage("aiku [options] [command]")
        .arg(help_arg())
        .arg(
            Arg::new("version")
                .short('V')
                .long("version")
                .action(ArgAction::Version)
                .help("버전을 출력합니다"),
        )
        .arg(
            Arg::new("json")
                .long("json")
                .action(ArgAction::SetTrue)
                .global(true)
                .help("결과를 JSON으로 출력합니다 (오류: {\"error\":{\"code\",\"detail\"}})"),
        )
        .arg(
            Arg::new("yes")
                .short('y')
                .long("yes")
                .action(ArgAction::SetTrue)
                .global(true)
                .help("쓰기 연산의 확인 절차를 생략합니다"),
        )
        .subcommand(
            base("login")
                .about("aiku.kr에 로그인합니다. 브라우저에서 연결을 승인합니다")
                .override_usage("aiku login [options]")
                .arg(
                    Arg::new("no-browser")
                        .long("no-browser")
                        .action(ArgAction::SetTrue)
                        .help("브라우저를 열지 않고 인증 주소만 출력합니다"),
                ),
        )
        .subcommand(
            base("logout")
                .about("토큰을 폐기하고 로컬 자격 증명을 삭제합니다")
                .override_usage("aiku logout"),
        )
        .subcommand(
            base("whoami")
                .about("로그인한 회원과 권한 단계를 조회합니다")
                .override_usage("aiku whoami [options]"),
        )
        .subcommand(
            base("completions")
                .about("셸 자동 완성 스크립트를 출력합니다 (bash, zsh, fish, powershell, elvish)")
                .override_usage("aiku completions <shell>")
                .arg(
                    Arg::new("shell")
                        .required(true)
                        .value_name("shell")
                        .value_parser(clap::value_parser!(clap_complete::Shell))
                        .help("셸 이름"),
                ),
        );

    match catalog {
        None => {
            root = root
                .after_help("\n로그인 후 사용 가능한 명령이 추가로 표시됩니다. 로그인: aiku login");
        }
        Some(catalog) => {
            let hidden = catalog.operations.len() - catalog.allowed_count();
            let mut note =
                String::from("\n명령별 인자는 `--help`로 확인합니다. 예: aiku members find --help");
            if hidden > 0 {
                note.push_str(&format!(
                    "\n권한이 없는 명령 {hidden}개는 표시하지 않습니다."
                ));
            }
            root = root.after_help(note);
            for node in tree(catalog) {
                if BUILTINS.contains(&node.word.as_str()) {
                    continue;
                }
                root = root.subcommand(node_command(&node, catalog, &["aiku"]));
            }
        }
    }
    root
}

/// The command words as a tree: areas, then subs or actions.
#[derive(Debug, Clone)]
pub struct Node {
    pub word: String,
    pub op: Option<usize>,
    pub children: Vec<Node>,
}

impl Node {
    fn insert(&mut self, words: &[String], index: usize) {
        match words.split_first() {
            None => self.op = Some(index),
            Some((first, rest)) => {
                let child = match self.children.iter().position(|c| &c.word == first) {
                    Some(i) => &mut self.children[i],
                    None => {
                        self.children.push(Node {
                            word: first.clone(),
                            op: None,
                            children: Vec::new(),
                        });
                        self.children.last_mut().expect("just pushed")
                    }
                };
                child.insert(rest, index);
            }
        }
    }

    /// Every operation under this node, itself included.
    pub fn ops(&self) -> Vec<usize> {
        let mut out: Vec<usize> = self.op.into_iter().collect();
        for child in &self.children {
            out.extend(child.ops());
        }
        out
    }
}

/// The areas in catalog order.
pub fn tree(catalog: &Catalog) -> Vec<Node> {
    let mut root = Node {
        word: String::new(),
        op: None,
        children: Vec::new(),
    };
    for (i, op) in catalog.operations.iter().enumerate() {
        root.insert(&op.command, i);
    }
    root.children
}

fn node_command(node: &Node, catalog: &Catalog, parents: &[&str]) -> Command {
    let mut path: Vec<&str> = parents.to_vec();
    path.push(&node.word);
    let words = path.join(" ");
    let ops = node.ops();
    let all_hidden = ops.iter().all(|i| !catalog.operations[*i].allowed);
    let mut cmd = base(node.word.clone()).hide(all_hidden);
    if let Some(index) = node.op {
        cmd = op_command(cmd, &catalog.operations[index], &words);
    }
    if !node.children.is_empty() {
        if node.op.is_none() {
            let actions: Vec<&str> = node.children.iter().map(|c| c.word.as_str()).collect();
            cmd = cmd
                .about(actions.join(" · "))
                .override_usage(format!("{words} <command>"))
                .subcommand_required(true)
                .arg_required_else_help(true);
        }
        for child in &node.children {
            cmd = cmd.subcommand(node_command(child, catalog, &path));
        }
    }
    cmd
}

fn op_command(cmd: Command, op: &Operation, words: &str) -> Command {
    let fields = op.fields();
    let mut after = Vec::new();
    after.push(format!(
        "\n종류: {}{}",
        catalog::risk_label(&op.risk),
        if op.allowed { "" } else { " (권한 없음)" }
    ));
    if op.risk == "high" {
        after.push(catalog::HIGH_RISK_NOTE.into());
    }
    if !op.examples.is_empty() {
        after.push("\n사용 예시:".into());
        for example in &op.examples {
            after.push(format!("  {example}"));
        }
    }
    let mut cmd = cmd
        .about(op.summary.clone())
        .override_usage(format!("{words} [options]"))
        .after_help(after.join("\n"));
    let has_required = fields.iter().any(|f| f.required);
    for field in &fields {
        cmd = cmd.arg(field_arg(field, has_required));
    }
    cmd.arg(
        Arg::new(INPUT_JSON)
            .long(INPUT_JSON)
            .value_name("json")
            .help("전체 인자를 JSON 객체로 전달합니다. 개별 옵션이 우선합니다"),
    )
}

pub fn flag_of(field: &Field) -> String {
    let flag = field.flag();
    if RESERVED_FLAGS.contains(&flag.as_str()) {
        format!("{flag}-value")
    } else {
        flag
    }
}

/// The parser of a value picked from a list, `null` (or `none`) included where there may
/// be no value.
fn options_parser(field: &Field) -> PossibleValuesParser {
    let values = field.options().into_iter().map(|option| {
        let nothing = option == schema::NULL;
        let value = PossibleValue::new(option);
        if nothing {
            value.alias("none")
        } else {
            value
        }
    });
    PossibleValuesParser::new(values)
}

/// Whether a word is an option (`--yes`, `--points=1`, `-y`) and not text that starts with
/// a hyphen (`- 뒤풀이`, `-1점`).
fn is_option(raw: &str) -> bool {
    if matches!(raw, "-h" | "-y") {
        return true;
    }
    let Some(rest) = raw.strip_prefix("--") else {
        return false;
    };
    let name = rest.split('=').next().unwrap_or(rest);
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn field_arg(field: &Field, has_required: bool) -> Arg {
    let mut help = field.description.clone().unwrap_or_default();
    if let Some(default) = &field.default {
        help.push_str(&format!(" 기본값: {default}."));
    }
    if field.is_file() {
        help.push_str(if field.is_array() {
            " 로컬 파일 경로. 복수 파일은 공백으로 구분합니다(예: a.pdf b.pdf)."
        } else {
            " 로컬 파일 경로."
        });
        if !field.is_array() && field.nullable {
            help.push_str(&format!(
                " {}을 지정하면 기존 파일을 제거합니다.",
                upload::CLEAR
            ));
        }
    }
    if field.required {
        help.push_str(" (필수)");
    }
    let mut arg = Arg::new(field.name.clone())
        .long(flag_of(field))
        .help(help.trim().to_string())
        .value_name(field.type_label());
    if field.is_file() {
        // Paths as typed: never split on commas, which file names may hold.
        if field.is_array() {
            arg = arg.num_args(1..);
        }
    } else if field.kind == Kind::Boolean {
        arg = arg
            .num_args(0..=1)
            .default_missing_value("true")
            .value_parser(options_parser(field));
    } else if !field.choices.is_empty() {
        arg = arg.value_parser(options_parser(field));
    } else if field.kind == Kind::String {
        // Text may start with a hyphen, but an option in its place means that the value
        // was left out: it must not become the text, least of all `--yes`.
        let checker = field.clone();
        arg = arg.allow_hyphen_values(true);
        arg = arg.value_parser(move |raw: &str| {
            if is_option(raw) {
                return Err("값 대신 옵션이 지정되었습니다".to_string());
            }
            checker.parse(raw).map(|_| raw.to_string())
        });
    } else if field.is_array() {
        let checker = field.clone();
        arg = arg.value_parser(move |raw: &str| checker.parse_list(raw).map(|_| raw.to_string()));
    } else {
        let checker = field.clone();
        arg = arg.value_parser(move |raw: &str| checker.parse(raw).map(|_| raw.to_string()));
    }
    if matches!(field.kind, Kind::Integer | Kind::Number) {
        // `--points -1` is a value, not a flag.
        arg = arg.allow_negative_numbers(true);
    }
    if field.is_array() {
        // Repeated (`--members 홍길동 --members 김철수`) or split on commas ("홍길동, 김철수").
        arg = arg.action(ArgAction::Append);
    }
    if field.required {
        arg = if has_required {
            arg.required_unless_present(INPUT_JSON)
        } else {
            arg.required(true)
        };
    }
    arg
}

/// The arguments object from the parsed flags (and `--input-json` under them).
pub fn args_from(matches: &ArgMatches, op: &Operation) -> Result<Value, Failure> {
    let mut map = match matches.get_one::<String>(INPUT_JSON) {
        None => Map::new(),
        Some(raw) => match serde_json::from_str::<Value>(raw) {
            Ok(Value::Object(map)) => map,
            _ => return Err(Failure::new(
                code::USAGE,
                "--input-json의 값은 JSON 객체여야 합니다. 예: --input-json '{\"member\":\"홍길동\"}'",
            )),
        },
    };
    for field in op.fields() {
        let values: Vec<&String> = match matches.get_many::<String>(&field.name) {
            Some(values) => values.collect(),
            None => continue,
        };
        let usage = |e: String| Failure::new(code::USAGE, format!("--{}: {e}", flag_of(&field)));
        let value = if field.is_file() {
            // Paths on this computer; `upload::prepare` reads them before anything is sent.
            if field.is_array() {
                Value::Array(
                    values
                        .into_iter()
                        .map(|v| Value::String(v.clone()))
                        .collect(),
                )
            } else if field.nullable && values[0] == upload::CLEAR {
                Value::Null
            } else {
                Value::String(values[0].clone())
            }
        } else if field.is_array() {
            let mut items = Vec::new();
            for raw in values {
                items.extend(field.parse_list(raw).map_err(usage)?);
            }
            Value::Array(items)
        } else {
            field.parse(values[0]).map_err(usage)?
        };
        map.insert(field.name.clone(), value);
    }
    Ok(Value::Object(map))
}

fn first_word(args: &[OsString]) -> Option<String> {
    args.iter()
        .skip(1)
        .map(|a| a.to_string_lossy().to_string())
        .find(|a| !a.starts_with('-'))
}

/// Runs `aiku` with these arguments and returns the exit code.
pub fn run(args: Vec<OsString>) -> i32 {
    let json = args.iter().skip(1).any(|a| a == "--json");
    match run_inner(&args, json) {
        Ok(code) => code,
        Err(failure) => {
            report(&failure, json);
            failure.exit_code()
        }
    }
}

pub fn report(failure: &Failure, json: bool) {
    if json {
        println!("{}", failure.to_json());
    } else {
        term::print_failure(failure);
    }
}

fn run_inner(args: &[OsString], json: bool) -> Result<i32, Failure> {
    let first = first_word(args);
    let flag = |names: &[&str]| args.iter().skip(1).any(|a| names.iter().any(|n| a == n));
    let wants_help = flag(&["-h", "--help"]);
    let wants_version = flag(&["-V", "--version"]);

    let mut session = Session::open();
    let builtin = first.as_deref().is_some_and(|w| BUILTINS.contains(&w));

    if first.is_none() && !wants_help && !wants_version {
        if !json && term::stdout_is_tty() && term::stdin_is_tty() {
            return tui::launch();
        }
        // Not a terminal: print the help instead of opening the screen.
        let catalog = session
            .as_mut()
            .ok()
            .and_then(|s| catalog::load(s, Policy::CacheFirst).ok())
            .map(|l| l.catalog);
        let _ = build(catalog.as_ref()).print_help();
        return Ok(0);
    }

    if wants_version && first.is_none() {
        println!("aiku {}", env!("CARGO_PKG_VERSION"));
        return Ok(0);
    }

    // An operation needs a sign-in; say so before anything else.
    if !builtin && first.is_some() {
        if let Err(failure) = &session {
            return Err(failure.clone());
        }
    }

    let needs_catalog = !builtin || first.as_deref() == Some("completions");
    let mut checked = false;
    let mut catalog = None;
    if needs_catalog {
        if let Ok(s) = session.as_mut() {
            match catalog::load(s, Policy::CacheFirst) {
                Ok(loaded) => {
                    checked = loaded.checked;
                    catalog = Some(loaded.catalog);
                }
                Err(failure) if first.is_some() && !builtin => return Err(failure),
                Err(_) => {}
            }
        }
    }

    let mut matches = build(catalog.as_ref()).try_get_matches_from(args);
    // What a cached catalog refuses may be new (a command, an option, a value it takes):
    // ask the gateway once.
    if let (Err(err), true, Ok(s)) = (&matches, needs_catalog && !checked, session.as_mut()) {
        if may_be_new(err.kind()) {
            if let Ok(loaded) = catalog::load(s, Policy::Revalidate) {
                catalog = Some(loaded.catalog);
                matches = build(catalog.as_ref()).try_get_matches_from(args);
            }
        }
    }
    let matches = match matches {
        Ok(matches) => matches,
        Err(err) => return handle_clap_error(err, json),
    };

    let globals = Globals {
        json: matches.get_flag("json"),
        yes: matches.get_flag("yes"),
    };
    match matches.subcommand() {
        Some(("login", sub)) => login(sub, &globals),
        Some(("logout", _)) => logout(&globals),
        Some(("whoami", _)) => whoami(session?, &globals),
        Some(("completions", sub)) => {
            let shell = *sub
                .get_one::<clap_complete::Shell>("shell")
                .expect("required by clap");
            let mut cmd = build(catalog.as_ref());
            clap_complete::generate(shell, &mut cmd, "aiku", &mut std::io::stdout());
            Ok(0)
        }
        Some(_) => {
            let catalog = catalog.ok_or_else(Failure::sign_in_first)?;
            let (words, leaf) = command_path(&matches);
            let op = catalog
                .operations
                .iter()
                .find(|op| op.command == words)
                .ok_or_else(|| {
                    Failure::new(
                        code::USAGE,
                        format!("존재하지 않는 명령입니다: {}", words.join(" ")),
                    )
                })?;
            let args = args_from(leaf, op)?;
            run_operation(&mut session?, op, args, &globals)
        }
        None => {
            let _ = build(catalog.as_ref()).print_help();
            Ok(0)
        }
    }
}

/// Whether a newer catalog could take what this error refuses.
fn may_be_new(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::InvalidSubcommand
            | ErrorKind::UnknownArgument
            | ErrorKind::InvalidValue
            | ErrorKind::ValueValidation
            | ErrorKind::MissingRequiredArgument
    )
}

struct Globals {
    json: bool,
    yes: bool,
}

pub fn command_path(matches: &ArgMatches) -> (Vec<String>, &ArgMatches) {
    let mut words = Vec::new();
    let mut current = matches;
    while let Some((name, sub)) = current.subcommand() {
        words.push(name.to_string());
        current = sub;
    }
    (words, current)
}

fn handle_clap_error(err: clap::Error, json: bool) -> Result<i32, Failure> {
    match err.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
            let _ = err.print();
            Ok(0)
        }
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand if !json => {
            let _ = err.print();
            Ok(2)
        }
        _ => Err(usage_failure(&err)),
    }
}

/// clap's error in plain Korean.
pub fn usage_failure(err: &clap::Error) -> Failure {
    let context = |kind| err.get(kind).map(|v| v.to_string());
    let arg = context(ContextKind::InvalidArg).unwrap_or_default();
    let value = context(ContextKind::InvalidValue).unwrap_or_default();
    let suggestion = context(ContextKind::SuggestedSubcommand)
        .or_else(|| context(ContextKind::SuggestedArg))
        .map(|s| format!(" 유사한 이름: `{s}`."))
        .unwrap_or_default();
    let detail = match err.kind() {
        ErrorKind::MissingRequiredArgument => format!("필수 인자가 누락되었습니다: {arg}"),
        ErrorKind::InvalidValue => {
            let valid = context(ContextKind::ValidValue)
                .map(|v| format!(" 허용되는 값: {v}."))
                .unwrap_or_default();
            if value.is_empty() {
                format!("{arg}의 값이 누락되었습니다.{valid}")
            } else {
                format!("{arg}에 허용되지 않는 값입니다: '{value}'.{valid}")
            }
        }
        ErrorKind::ValueValidation => {
            let why = std::error::Error::source(err)
                .map(|e| e.to_string())
                .unwrap_or_default();
            format!("{arg}의 값이 유효하지 않습니다: '{value}'. {why}.")
        }
        ErrorKind::UnknownArgument => format!("존재하지 않는 옵션입니다: {arg}.{suggestion}"),
        ErrorKind::InvalidSubcommand => {
            let name = context(ContextKind::InvalidSubcommand).unwrap_or_default();
            format!("존재하지 않는 명령입니다: {name}.{suggestion}")
        }
        ErrorKind::MissingSubcommand | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
            "하위 명령을 지정해야 합니다.".to_string()
        }
        ErrorKind::ArgumentConflict => format!("함께 사용할 수 없는 옵션입니다: {arg}."),
        ErrorKind::TooManyValues | ErrorKind::WrongNumberOfValues => {
            format!("값의 개수가 유효하지 않습니다: {arg}.")
        }
        _ => {
            let rendered = err.render().to_string();
            let first = rendered
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches("error: ");
            format!("명령을 해석할 수 없습니다: {first}.")
        }
    };
    Failure::new(
        code::USAGE,
        format!("{} 사용법은 `--help`로 확인합니다.", detail.trim_end()),
    )
}

fn login(matches: &ArgMatches, globals: &Globals) -> Result<i32, Failure> {
    let actor = auth::login(&LoginOptions {
        open_browser: !matches.get_flag("no-browser"),
        json: globals.json,
    })?;
    if globals.json {
        println!(
            "{}",
            serde_json::to_string(&actor).expect("an actor serialises")
        );
    }
    Ok(0)
}

fn logout(globals: &Globals) -> Result<i32, Failure> {
    let outcome = auth::logout()?;
    if globals.json {
        println!("{}", serde_json::json!({ "status": outcome.state() }));
    } else {
        println!("{}", outcome.text());
    }
    Ok(0)
}

fn whoami(mut session: Session, globals: &Globals) -> Result<i32, Failure> {
    let loaded = catalog::load(&mut session, Policy::Revalidate)?;
    let actor = loaded.catalog.actor;
    if globals.json {
        println!(
            "{}",
            serde_json::json!({
                "id": actor.id,
                "name": actor.name,
                "generation": actor.generation,
                "grade": actor.grade,
                "positions": actor.positions,
                "level": actor.level,
                "base_url": session.api().base(),
            })
        );
        return Ok(0);
    }
    let titles = (!actor.positions.is_empty()).then(|| actor.positions.join(", "));
    let value = serde_json::json!({
        "이름": actor.name,
        "기수": actor.generation,
        "등급": actor.grade_label,
        "직책": titles,
        "권한": catalog::level_label(&actor.level),
        "회원 id": actor.id,
        "서버": session.api().base(),
    });
    term::print_lines(&render::render(&value, term::width()));
    if !loaded.checked {
        term::print_lines(&[vec![seg(
            "(서버에 연결할 수 없어 저장된 정보를 표시합니다)",
            Tone::Muted,
        )]]);
    }
    Ok(0)
}

/// A line moved two columns to the right.
fn indented(mut line: render::Line) -> render::Line {
    line.insert(0, seg("  ", Tone::Plain));
    line
}

/// Text whole, wrapped to the width: the first line `indent` columns in, the rest two more.
fn hanging(text: &str, indent: usize, width: usize, tone: Tone) -> Vec<render::Line> {
    render::wrap(text, width.saturating_sub(indent + 2))
        .into_iter()
        .enumerate()
        .map(|(i, piece)| {
            let columns = if i == 0 { indent } else { indent + 2 };
            vec![seg(" ".repeat(columns), Tone::Plain), seg(piece, tone)]
        })
        .collect()
}

/// `대상 3명`: the start of a part of the plan.
fn heading(label: &str, count: String) -> render::Line {
    vec![
        seg(format!("  {label} "), Tone::Key),
        seg(count, Tone::Header),
    ]
}

/// The lines every question starts with: the command, whether it can be undone, and what
/// follows.
fn head_lines(op: &Operation, follows: &str) -> Vec<render::Line> {
    let mut lines = vec![vec![
        seg(format!("{} ", catalog::risk_label(&op.risk)), Tone::Title),
        seg(format!("aiku {}", op.words()), Tone::Header),
    ]];
    if op.risk == "high" {
        lines.push(vec![seg(catalog::HIGH_RISK_NOTE, Tone::Header)]);
    }
    lines.push(vec![seg(follows, Tone::Muted)]);
    lines
}

/// The lines that show what a write will send, for an operation without a dry run.
pub fn preview_lines(op: &Operation, args: &Value, width: usize) -> Vec<render::Line> {
    let mut lines = head_lines(op, "요청 인자");
    match args.as_object() {
        Some(map) if !map.is_empty() => {
            let shown = render::render(args, width.saturating_sub(2));
            lines.extend(shown.into_iter().map(indented));
        }
        _ => lines.push(vec![seg("  (인자 없음)", Tone::Muted)]),
    }
    lines
}

/// Whether the operation takes `dry_run`: the database can then say what it would do.
pub fn has_dry_run(op: &Operation) -> bool {
    op.input
        .get("properties")
        .and_then(|p| p.get(DRY_RUN))
        .is_some()
}

const DRY_RUN: &str = "dry_run";

/// Keys of a dry run's answer shown on their own lines, not in the generic part
/// (`count` too when the members are listed, which it counts).
const PLAN_KEYS: [&str; 7] = [
    "dry_run",
    "batch",
    "members",
    "rows_changed",
    "tables",
    "uploads",
    "warnings",
];

/// What a plan says of a member that is no more than who they are.
const MEMBER_KEYS: [&str; 7] = [
    "id",
    "member_id",
    "name",
    "generation",
    "generation_number",
    "grade",
    "department",
];

/// The widest a plan is written: longer lines are hard to read, however wide the terminal.
const PLAN_WIDTH: usize = 100;

fn plan_width() -> usize {
    term::width().min(PLAN_WIDTH)
}

/// The lines that show a write's plan, as the database answered its dry run: what it
/// would do, to whom, how many rows it would change and, next to the question, what it
/// warns of.
pub fn plan_lines(op: &Operation, plan: &Value, width: usize) -> Vec<render::Line> {
    let mut lines = plan_head(op);
    lines.extend(plan_body(plan, width));
    lines.extend(plan_warnings(plan, width));
    lines
}

pub fn plan_head(op: &Operation) -> Vec<render::Line> {
    head_lines(op, "미리보기 (저장되지 않음)")
}

/// The changes that do not fit the society's rules, each whole; no lines when all fit.
pub fn plan_warnings(plan: &Value, width: usize) -> Vec<render::Line> {
    let warnings = match plan.get("warnings").and_then(Value::as_array) {
        Some(warnings) if !warnings.is_empty() => warnings,
        _ => return Vec::new(),
    };
    let mut lines = vec![heading(
        "규칙에 맞지 않는 변경",
        format!("{}건", warnings.len()),
    )];
    for warning in warnings {
        lines.extend(hanging(&text_of(warning), 4, width, Tone::Plain));
    }
    lines
}

/// Everything the plan holds but its warnings.
pub fn plan_body(plan: &Value, width: usize) -> Vec<render::Line> {
    let inner = width.saturating_sub(2);
    let Some(map) = plan.as_object() else {
        let shown = render::render(plan, inner);
        return shown.into_iter().map(indented).collect();
    };
    let members = map.get("members").and_then(Value::as_array);
    let rest: Map<String, Value> = map
        .iter()
        .filter(|(key, _)| !PLAN_KEYS.contains(&key.as_str()))
        .filter(|(key, _)| !(members.is_some() && key.as_str() == "count"))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    let mut lines = Vec::new();
    if !rest.is_empty() {
        let shown = render::render(&Value::Object(rest), inner);
        lines.extend(shown.into_iter().map(indented));
    }
    if let Some(members) = members {
        lines.push(heading("대상", format!("{}명", members.len())));
        lines.extend(member_lines(members, width));
    }
    if let Some(uploads) = map.get("uploads").and_then(Value::as_array) {
        lines.push(heading("업로드 파일", format!("{}개", uploads.len())));
        for entry in uploads {
            let name = entry.get("name").and_then(Value::as_str).unwrap_or("?");
            let mut line = vec![seg(format!("    {name}"), Tone::Plain)];
            if let Some(bytes) = entry.get("bytes").and_then(Value::as_u64) {
                let size = upload::size_label(bytes);
                line.push(seg(format!("  {size}"), Tone::Muted));
            }
            lines.push(line);
        }
    }
    if let Some(rows) = map.get("rows_changed").and_then(Value::as_i64) {
        let tables: Vec<&str> = map
            .get("tables")
            .and_then(Value::as_array)
            .map(|t| t.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let tables = tables.join(", ");
        let mut line = heading("변경 행", format!("{rows}개"));
        let used = render::plain(&line).width();
        if tables.is_empty() {
            lines.push(line);
        } else if used + tables.width() + 3 <= width {
            line.push(seg(format!(" ({tables})"), Tone::Muted));
            lines.push(line);
        } else {
            lines.push(line);
            lines.extend(hanging(&tables, 4, width, Tone::Muted));
        }
    }
    lines
}

/// The members a plan reaches: their names one after another, or a line for each when the
/// plan says more of them, such as what is deleted with a member.
fn member_lines(members: &[Value], width: usize) -> Vec<render::Line> {
    let details: Vec<String> = members.iter().map(member_detail).collect();
    if details.iter().all(String::is_empty) {
        let names: Vec<String> = members.iter().map(member_label).collect();
        return hanging(&names.join(", "), 4, width, Tone::Plain);
    }
    let mut lines = Vec::new();
    for (member, detail) in members.iter().zip(&details) {
        let text = format!("{}  {detail}", member_label(member));
        lines.extend(hanging(text.trim_end(), 4, width, Tone::Plain));
    }
    lines
}

/// What a plan says of a member besides who they are, on one line; empty when nothing.
fn member_detail(member: &Value) -> String {
    let Some(map) = member.as_object() else {
        return String::new();
    };
    let rest: Map<String, Value> = map
        .iter()
        .filter(|(key, _)| !MEMBER_KEYS.contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    said(&Value::Object(rest))
        .map(|value| render::compact(&value))
        .unwrap_or_default()
}

/// A value without what says nothing in it: nulls, `false`, zeros and what is empty.
fn said(value: &Value) -> Option<Value> {
    match value {
        Value::Null | Value::Bool(false) => None,
        Value::Number(number) if number.as_f64() == Some(0.0) => None,
        Value::String(text) if text.is_empty() => None,
        Value::Array(items) if items.is_empty() => None,
        Value::Object(map) => {
            let kept: Map<String, Value> = map
                .iter()
                .filter_map(|(key, value)| said(value).map(|value| (key.clone(), value)))
                .collect();
            (!kept.is_empty()).then_some(Value::Object(kept))
        }
        other => Some(other.clone()),
    }
}

fn text_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// A member as `이름(8기)`, or the value as text when it is no member object.
fn member_label(member: &Value) -> String {
    render::person_label(member).unwrap_or_else(|| text_of(member))
}

/// The line after a write that was kept: how to take it back.
pub fn undo_hint(result: &Value) -> Option<String> {
    if result.get(DRY_RUN) != Some(&Value::Bool(false)) {
        return None;
    }
    let batch = result.get("batch").and_then(Value::as_str)?;
    Some(format!("되돌리기: aiku history undo --batch {batch}"))
}

fn refuse_without_yes() -> Result<(), Failure> {
    if !term::stdin_is_tty() {
        return Err(Failure::new(
            code::CONFIRM_REQUIRED,
            "쓰기 연산은 확인이 필요합니다. 비대화형 환경에서는 --yes를 지정해야 합니다.",
        ));
    }
    if !term::confirm("실행하시겠습니까?") {
        return Err(Failure::new(code::CANCELLED, "실행하지 않았습니다."));
    }
    Ok(())
}

/// Runs an operation. A write asks first, unless `--yes`: when it takes `dry_run`, the
/// database's own plan is shown (a dry run), otherwise the arguments it will send. An
/// explicit `--dry-run` runs once and prints the plan.
fn run_operation(
    session: &mut Session,
    op: &Operation,
    mut args: Value,
    globals: &Globals,
) -> Result<i32, Failure> {
    let files = upload::prepare(op, &mut args)?;
    if !files.is_empty() && !is_dry_run(&args) {
        return run_with_uploads(session, op, args, &files, globals);
    }
    if keeps(op, &args) && !globals.yes {
        if has_dry_run(op) {
            let plan = session.call(&op.name, &dry(&args))?;
            term::eprint_lines(&plan_lines(op, &plan, plan_width()));
        } else {
            term::eprint_lines(&preview_lines(op, &args, plan_width()));
        }
        refuse_without_yes()?;
    }
    let result = session
        .call(&op.name, &args)
        .map_err(|failure| may_be_saved(op, &args, failure))?;
    print_result(&result, globals);
    Ok(0)
}

fn is_dry_run(args: &Value) -> bool {
    args.get(DRY_RUN) == Some(&Value::Bool(true))
}

/// Whether running the operation with these arguments saves something: a write, unless
/// they ask for a dry run. That is what needs a yes.
pub fn keeps(op: &Operation, args: &Value) -> bool {
    op.is_write() && !is_dry_run(args)
}

const MAY_BE_SAVED: &str = "변경이 이미 저장되었을 수 있습니다. 다시 실행하기 전에 \
     조회 명령 또는 `aiku history list`로 저장 여부를 확인하세요.";

/// The failure of a run. A write that got no answer may have been saved, and running it
/// again would save it twice, so the failure says to look first.
pub fn may_be_saved(op: &Operation, args: &Value, mut failure: Failure) -> Failure {
    if failure.code == code::UNANSWERED && keeps(op, args) {
        failure.detail = format!("{} {MAY_BE_SAVED}", failure.detail);
    }
    failure
}

/// The arguments with `dry_run: true`.
pub fn dry(args: &Value) -> Value {
    let mut preview = args.clone();
    if let Some(map) = preview.as_object_mut() {
        map.insert(DRY_RUN.into(), Value::Bool(true));
    }
    preview
}

/// A write with files: the dry run (which says where each file goes), the yes unless
/// `--yes`, each file to the bucket, then the real run naming the uploaded files.
fn run_with_uploads(
    session: &mut Session,
    op: &Operation,
    args: Value,
    files: &[upload::LocalFile],
    globals: &Globals,
) -> Result<i32, Failure> {
    if !has_dry_run(op) {
        return Err(Failure::new(
            code::USAGE,
            "미리보기(dry_run)를 지원하지 않는 명령은 파일을 업로드할 수 없습니다.",
        ));
    }
    let preview = dry(&args);
    let mut plan = session.call(&op.name, &preview)?;
    if !globals.yes {
        let answered = std::time::Instant::now();
        term::eprint_lines(&plan_lines(op, &plan, plan_width()));
        refuse_without_yes()?;
        // The URLs last a few minutes; after a long wait at the question, ask again.
        let life = upload::expires_in(&plan).unwrap_or(600);
        if answered.elapsed().as_secs() + 30 >= life {
            plan = session.call(&op.name, &preview)?;
        }
    }
    let targets = upload::targets(files, &plan)?;
    upload::put_all(files, &targets)?;
    let result = session
        .call(&op.name, &upload::with_paths(&args, files, &targets))
        .map_err(|failure| may_be_saved(op, &args, failure))?;
    print_result(&result, globals);
    Ok(0)
}

fn print_result(result: &Value, globals: &Globals) {
    let result = upload::without_urls(result);
    if globals.json {
        let mut out = std::io::stdout();
        let _ = writeln!(
            out,
            "{}",
            serde_json::to_string(&result).expect("a JSON value serialises")
        );
    } else {
        term::print_lines(&render::render(&result, term::width()));
        if let Some(hint) = undo_hint(&result) {
            term::print_lines(&[vec![seg(hint, Tone::Muted)]]);
        }
    }
}

/// What the command screen says of an operation that uploads files: it does not run
/// them (the progress of an upload needs the terminal), the shell does.
pub fn uploads_note(op: &Operation) -> String {
    format!(
        "파일 업로드 연산은 이 화면에서 지원하지 않습니다. 터미널에서 실행합니다: aiku {}",
        op.words()
    )
}

/// The base URL shown to people: without the scheme, and only when it is not aiku.kr.
pub fn custom_base() -> Option<String> {
    let base = paths::base_url();
    (base != paths::DEFAULT_BASE_URL).then(|| {
        base.trim_start_matches("https://")
            .trim_start_matches("http://")
            .to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn catalog() -> Catalog {
        Catalog::parse(json!({
            "actor": { "id": "m-1", "name": "홍길동", "generation": "7기", "level": "presidency" },
            "operations": [
                {
                    "name": "members.find", "command": ["members", "find"], "summary": "회원을 찾습니다.",
                    "risk": "read", "allowed": true,
                    "input": { "type": "object", "properties": {
                        "query": { "type": "string" },
                        "generation": { "type": "integer", "exclusiveMinimum": 0 }
                    }, "required": ["query"] }
                },
                {
                    "name": "attendance.set", "command": ["attendance", "set"], "summary": "출결을 고칩니다.",
                    "risk": "low", "allowed": true,
                    "input": { "type": "object", "properties": {
                        "status": { "type": "string", "enum": ["present", "absent"] },
                        "tags": { "type": "array", "items": { "type": "string" } },
                        "excused": { "type": "boolean" }
                    }, "required": ["status"] }
                },
                {
                    "name": "attendance.mark", "command": ["attendance", "mark"], "summary": "여럿을 한 번에 적습니다.",
                    "risk": "low", "allowed": true,
                    "input": { "type": "object", "properties": {
                        "members": { "anyOf": [
                            { "type": "array", "items": { "type": "string" }, "minItems": 1 },
                            { "type": "string" }
                        ] },
                        "points": { "type": "number", "multipleOf": 0.5 },
                        "title": { "type": "string" },
                        "numbers": { "anyOf": [
                            { "type": "array", "items": { "type": "integer" }, "minItems": 1 },
                            { "type": "string", "minLength": 1 }
                        ] },
                        "rank": { "anyOf": [{ "type": "integer" }, { "type": "null" }] },
                        "overnight": { "type": ["boolean", "null"] },
                        "dry_run": { "type": "boolean" }
                    }, "required": ["title"] }
                },
                {
                    "name": "points.rules.list", "command": ["points", "rules", "list"], "summary": "규칙.",
                    "risk": "read", "allowed": false, "input": { "type": "object", "properties": {} }
                }
            ]
        }))
        .unwrap()
    }

    fn parse(args: &[&str]) -> Result<ArgMatches, clap::Error> {
        build(Some(&catalog())).try_get_matches_from(args)
    }

    #[test]
    fn the_command_tree_is_valid() {
        build(Some(&catalog())).debug_assert();
        build(None).debug_assert();
    }

    #[test]
    fn flags_become_typed_arguments() {
        let catalog = catalog();
        let m = parse(&[
            "aiku",
            "members",
            "find",
            "--query",
            "홍",
            "--generation",
            "7",
        ])
        .unwrap();
        let (words, leaf) = command_path(&m);
        assert_eq!(words, ["members", "find"]);
        let args = args_from(leaf, &catalog.operations[0]).unwrap();
        assert_eq!(args, json!({ "query": "홍", "generation": 7 }));
    }

    #[test]
    fn enums_arrays_and_booleans() {
        let catalog = catalog();
        let m = parse(&[
            "aiku",
            "attendance",
            "set",
            "--status",
            "present",
            "--tags",
            "a",
            "--tags",
            "b",
            "--excused",
        ])
        .unwrap();
        let (_, leaf) = command_path(&m);
        let args = args_from(leaf, &catalog.operations[1]).unwrap();
        assert_eq!(
            args,
            json!({ "status": "present", "tags": ["a", "b"], "excused": true })
        );
        let err = parse(&["aiku", "attendance", "set", "--status", "late"]).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidValue);
        assert!(usage_failure(&err).detail.contains("present, absent"));
    }

    #[test]
    fn an_unknown_command_is_named() {
        let err = parse(&["aiku", "members", "enlist"]).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidSubcommand);
        assert!(usage_failure(&err).detail.contains("명령입니다: enlist."));
    }

    #[test]
    fn required_flags_and_korean_errors() {
        let err = parse(&["aiku", "members", "find"]).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::MissingRequiredArgument);
        assert!(usage_failure(&err).detail.contains("--query"));
        let err = parse(&[
            "aiku",
            "members",
            "find",
            "--query",
            "a",
            "--generation",
            "0",
        ])
        .unwrap_err();
        assert!(
            usage_failure(&err).detail.contains("1 이상"),
            "{:?}",
            usage_failure(&err)
        );
    }

    #[test]
    fn input_json_satisfies_required_flags() {
        let catalog = catalog();
        let m = parse(&[
            "aiku",
            "members",
            "find",
            "--input-json",
            r#"{"query":"홍"}"#,
        ])
        .unwrap();
        let (_, leaf) = command_path(&m);
        assert_eq!(
            args_from(leaf, &catalog.operations[0]).unwrap(),
            json!({ "query": "홍" })
        );
    }

    #[test]
    fn three_word_commands_and_hidden_operations() {
        assert!(parse(&["aiku", "points", "rules", "list"]).is_ok());
        let help = build(Some(&catalog())).render_help().to_string();
        assert!(help.contains("members"));
        assert!(!help.contains("points"), "{help}");
        assert!(help.contains("권한이 없는 명령 1개"));
    }

    #[test]
    fn a_list_flag_repeats_and_splits_and_numbers_may_be_negative() {
        let catalog = catalog();
        let m = parse(&[
            "aiku",
            "attendance",
            "mark",
            "--members",
            "홍길동, 김철수",
            "--members",
            "박민수",
            "--points",
            "-1",
            "--title",
            "지각",
            "--dry-run",
        ])
        .unwrap();
        let (words, leaf) = command_path(&m);
        assert_eq!(words, ["attendance", "mark"]);
        let op = &catalog.operations[2];
        assert!(has_dry_run(op));
        assert!(!has_dry_run(&catalog.operations[1]));
        assert_eq!(
            args_from(leaf, op).unwrap(),
            json!({ "members": ["홍길동", "김철수", "박민수"], "points": -1.0, "title": "지각", "dry_run": true })
        );
    }

    /// The arguments of `aiku attendance mark` with a title and these flags.
    fn mark(flags: &[&str]) -> Value {
        let catalog = catalog();
        let mut words = vec!["aiku", "attendance", "mark", "--title", "지각"];
        words.extend(flags);
        let matches = parse(&words).unwrap();
        let (_, leaf) = command_path(&matches);
        args_from(leaf, &catalog.operations[2]).unwrap()
    }

    #[test]
    fn a_value_that_may_be_null_takes_null_or_none() {
        for typed in ["null", "none"] {
            assert_eq!(
                mark(&["--rank", typed, "--overnight", typed]),
                json!({ "title": "지각", "rank": null, "overnight": null })
            );
        }
        assert_eq!(
            mark(&["--rank", "2", "--overnight"]),
            json!({ "title": "지각", "rank": 2, "overnight": true })
        );
        let err = parse(&["aiku", "attendance", "mark", "--rank", "x"]).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::ValueValidation);
    }

    #[test]
    fn numbers_are_text_or_a_json_array() {
        assert_eq!(mark(&["--numbers", "3-4"])["numbers"], json!("3-4"));
        assert_eq!(mark(&["--numbers", "[3, 4]"])["numbers"], json!([3, 4]));
        let err = parse(&["aiku", "attendance", "mark", "--numbers", "[3,"]).unwrap_err();
        assert!(usage_failure(&err).detail.contains("JSON"));
    }

    #[test]
    fn text_may_start_with_a_hyphen_but_is_never_an_option() {
        let catalog = catalog();
        for typed in ["- 뒤풀이", "-1점", "-- 공지", "---"] {
            let matches = parse(&["aiku", "attendance", "mark", "--title", typed]).unwrap();
            let (_, leaf) = command_path(&matches);
            let args = args_from(leaf, &catalog.operations[2]).unwrap();
            assert_eq!(args, json!({ "title": typed }));
        }
        // A value left out must not swallow the option after it, nor one mistyped.
        for next in ["--yes", "-y", "--points=1", "--dryrun", "--help"] {
            let err = parse(&["aiku", "attendance", "mark", "--title", next]).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::ValueValidation, "{next}");
            let detail = usage_failure(&err).detail;
            assert!(detail.contains("값 대신 옵션"), "{detail}");
        }
    }

    #[test]
    fn a_write_without_an_answer_says_it_may_be_saved() {
        let catalog = catalog();
        let (read, write) = (&catalog.operations[0], &catalog.operations[2]);
        let unanswered = || Failure::unanswered("operation timed out");
        let real = json!({ "title": "지각" });
        let failure = may_be_saved(write, &real, unanswered());
        assert_eq!(failure.code, code::UNANSWERED);
        assert!(failure.detail.contains("이미 저장되었을 수 있습니다"));
        // Nothing is saved by a read, by a dry run or without a connection.
        assert!(keeps(write, &real) && !keeps(write, &dry(&real)) && !keeps(read, &real));
        assert_eq!(may_be_saved(read, &real, unanswered()), unanswered());
        assert_eq!(may_be_saved(write, &dry(&real), unanswered()), unanswered());
        let offline = Failure::network("refused");
        assert_eq!(may_be_saved(write, &real, offline.clone()), offline);
    }

    /// The plan of `aiku attendance mark` as text.
    fn plan_text(plan: &Value, width: usize) -> String {
        let catalog = catalog();
        let lines = plan_lines(&catalog.operations[2], plan, width);
        let lines: Vec<String> = lines.iter().map(render::plain).collect();
        lines.join("\n")
    }

    #[test]
    fn a_plan_says_what_goes_with_each_member() {
        let plan = json!({
            "members": [
                {
                    "id": "m-1", "name": "홍길동", "generation": "8기",
                    "deleted": { "account": false, "attendance": 24, "access": 0 },
                    "kept_as_name": { "talks": 3, "news": null }
                },
                { "id": "m-2", "name": "김철수", "generation": "8기", "deleted": { "access": 0 } }
            ]
        });
        let text = plan_text(&plan, 100);
        assert!(text.contains("대상 2명"), "{text}");
        let line = "    홍길동(8기)  deleted (attendance 24), kept_as_name (talks 3)";
        assert!(text.contains(line), "{text}");
        assert!(text.ends_with("    김철수(8기)"), "{text}");
        assert!(!text.contains("account") && !text.contains("m-1"), "{text}");
    }

    #[test]
    fn a_plan_ends_with_its_warnings_whole() {
        let long = "김철수(9기)의 등급은 시니어이지만 해당 기수의 등급은 주니어입니다.";
        let plan = json!({
            "members": [{ "id": "m-1", "name": "김철수", "generation": "9기" }],
            "rows_changed": 1, "tables": ["members"],
            "warnings": ["첫 번째 경고입니다.", long]
        });
        let text = plan_text(&plan, 60);
        let at = |part: &str| text.find(part).unwrap_or_else(|| panic!("{part}: {text}"));
        assert!(at("변경 행 1개 (members)") < at("규칙에 맞지 않는 변경 2건"));
        assert!(text.contains("    첫 번째 경고입니다."), "{text}");
        let words: Vec<&str> = text.split_whitespace().collect();
        assert!(words.join(" ").ends_with(long), "nothing is cut: {text}");
        assert!(text.lines().all(|line| line.width() <= 60), "{text}");
        assert!(!text.contains("warnings"), "{text}");
    }

    #[test]
    fn a_plan_shows_its_members_and_rows() {
        let catalog = catalog();
        let plan = json!({
            "dry_run": true, "rule": "운영진 감점", "points_each": -1.0, "count": 2,
            "members": [
                { "id": "m-1", "name": "홍길동", "generation": "7기" },
                { "id": "m-2", "name": "김철수", "generation": "8기" }
            ],
            "rows_changed": 3, "tables": ["point_event_members", "point_events"]
        });
        let text: Vec<String> = plan_lines(&catalog.operations[2], &plan, 100)
            .iter()
            .map(render::plain)
            .collect();
        let text = text.join("\n");
        assert!(text.contains("aiku attendance mark"), "{text}");
        assert!(text.contains("미리보기"), "{text}");
        assert!(text.contains("rule         운영진 감점"), "{text}");
        assert!(text.contains("대상 2명"), "{text}");
        assert!(text.contains("홍길동(7기), 김철수(8기)"), "{text}");
        assert!(
            text.contains("변경 행 3개 (point_event_members, point_events)"),
            "{text}"
        );
        assert!(!text.contains("count"), "the members say how many: {text}");
        assert!(!text.contains("dry_run"), "{text}");

        // Anything else is rendered as it is.
        let other: Vec<String> = plan_lines(&catalog.operations[2], &json!(["a"]), 100)
            .iter()
            .map(render::plain)
            .collect();
        assert!(other.join("\n").contains("• a"), "{other:?}");
    }

    #[test]
    fn a_kept_write_says_how_to_undo_it() {
        assert_eq!(
            undo_hint(&json!({ "dry_run": false, "batch": "b-1" })).as_deref(),
            Some("되돌리기: aiku history undo --batch b-1")
        );
        assert_eq!(undo_hint(&json!({ "dry_run": true })), None);
        assert_eq!(undo_hint(&json!({ "updated": 1 })), None);
    }
}
