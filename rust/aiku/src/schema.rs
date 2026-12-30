//! An operation's arguments, read from the JSON Schema (draft 2020-12) that zod writes:
//! one field per property, which the CLI turns into a flag and the TUI into a form row.

use serde_json::{Map, Number, Value};

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    String,
    Integer,
    Number,
    Boolean,
    /// Objects, mixed types and anything else: typed as JSON.
    Json,
    Array(Box<Kind>),
    /// A path on this computer, uploaded with the operation (an argument the catalog
    /// names in the operation's `uploads`); never read from the schema itself.
    File,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// The property name, `include_ob`.
    pub name: String,
    pub kind: Kind,
    pub required: bool,
    pub description: Option<String>,
    /// The allowed values, as written on the command line.
    pub choices: Vec<String>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub format: Option<String>,
    pub default: Option<Value>,
    /// Whether `null` is allowed (a `null` branch of `anyOf`, or `"type": [.., "null"]`).
    pub nullable: bool,
    /// Text for which the operation also takes an array (`"3-4"` or `[3, 4]`), which may be
    /// typed as JSON.
    pub or_array: bool,
}

/// Typed for a value that may be `null`: there is none. `none` says the same, as it does
/// for a file.
pub const NULL: &str = "null";
const NULL_WORDS: [&str; 2] = [NULL, "none"];

/// The fields of an object schema, in the schema's order.
pub fn fields(input: &Value) -> Vec<Field> {
    let Some(properties) = input.get("properties").and_then(Value::as_object) else {
        return Vec::new();
    };
    let required: Vec<&str> = input
        .get("required")
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    properties
        .iter()
        .map(|(name, schema)| field(name, schema, required.contains(&name.as_str())))
        .collect()
}

/// The schema itself, or the one branch of `anyOf` / `oneOf` that is not `null`. A list
/// typed as an array or as one item (`list()` in @aiku/core: `["a", "b"]` or `"a, b"`)
/// is its array branch, so it becomes a flag that repeats and splits on commas; any
/// other mix with a text branch is that text branch.
fn unwrap_nullable(schema: &Value) -> &Value {
    for key in ["anyOf", "oneOf"] {
        if let Some(branches) = schema.get(key).and_then(Value::as_array) {
            let real: Vec<&Value> = branches
                .iter()
                .filter(|b| b.get("type").and_then(Value::as_str) != Some("null"))
                .collect();
            if real.len() == 1 {
                return real[0];
            }
            if let Some(list) = list_branch(&real) {
                return list;
            }
            // Any other mix with a text branch ("3-4" or [3, 4] for numbers, "1등" or 1
            // for a rank) is typed as text on the command line: the database reads it.
            if let Some(text) = real.iter().find(|b| type_name(b) == Some("string")) {
                return text;
            }
        }
    }
    schema
}

/// The array branch, when every other branch is one item of that array.
fn list_branch<'a>(branches: &[&'a Value]) -> Option<&'a Value> {
    let (arrays, items): (Vec<&Value>, Vec<&Value>) = branches
        .iter()
        .copied()
        .partition(|b| b.get("type").and_then(Value::as_str) == Some("array"));
    let [array] = arrays.as_slice() else {
        return None;
    };
    let item_type = array.get("items").and_then(type_name)?;
    (!items.is_empty() && items.iter().all(|b| type_name(b) == Some(item_type))).then_some(*array)
}

fn type_name(schema: &Value) -> Option<&str> {
    match schema.get("type") {
        Some(Value::String(name)) => Some(name),
        Some(Value::Array(names)) => {
            let real: Vec<&str> = names
                .iter()
                .filter_map(Value::as_str)
                .filter(|n| *n != "null")
                .collect();
            (real.len() == 1).then(|| real[0])
        }
        _ => None,
    }
}

fn kind_of(schema: &Value) -> Kind {
    let schema = unwrap_nullable(schema);
    match type_name(schema) {
        Some("string") => Kind::String,
        Some("integer") => Kind::Integer,
        Some("number") => Kind::Number,
        Some("boolean") => Kind::Boolean,
        Some("array") => Kind::Array(Box::new(
            schema.get("items").map(kind_of).unwrap_or(Kind::Json),
        )),
        Some(_) => Kind::Json,
        None => {
            // An enum or const without a type: take the type of its values.
            let values = choices_of(schema);
            if !values.is_empty() {
                match schema.get("enum").and_then(|e| e.get(0)) {
                    Some(Value::Number(n)) if n.is_i64() => Kind::Integer,
                    Some(Value::Number(_)) => Kind::Number,
                    _ => Kind::String,
                }
            } else {
                Kind::Json
            }
        }
    }
}

fn choices_of(schema: &Value) -> Vec<String> {
    let schema = unwrap_nullable(schema);
    let values: Vec<&Value> = if let Some(values) = schema.get("enum").and_then(Value::as_array) {
        values.iter().collect()
    } else if let Some(value) = schema.get("const") {
        vec![value]
    } else {
        Vec::new()
    };
    values
        .into_iter()
        .filter_map(|v| match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            Value::Bool(b) => Some(b.to_string()),
            _ => None,
        })
        .collect()
}

fn field(name: &str, schema: &Value, required: bool) -> Field {
    let inner = unwrap_nullable(schema);
    let get_f64 = |key: &str| inner.get(key).and_then(Value::as_f64);
    // zod writes Number.MAX_SAFE_INTEGER as the bound of .int(); that is no real limit.
    let bound = |v: Option<f64>| v.filter(|b| b.abs() < 9.0e15);
    let kind = kind_of(schema);
    let or_array = kind == Kind::String && takes_array(schema);
    // An integer above 0 is an integer of at least 1.
    let step = if kind == Kind::Integer { 1.0 } else { 0.0 };
    let minimum = get_f64("minimum").or(get_f64("exclusiveMinimum").map(|m| m + step));
    let maximum = get_f64("maximum").or(get_f64("exclusiveMaximum").map(|m| m - step));
    Field {
        name: name.to_string(),
        kind,
        required,
        description: schema
            .get("description")
            .or_else(|| inner.get("description"))
            .and_then(Value::as_str)
            .map(str::to_string),
        choices: choices_of(schema),
        minimum: bound(minimum),
        maximum: bound(maximum),
        format: inner
            .get("format")
            .and_then(Value::as_str)
            .map(str::to_string),
        default: schema
            .get("default")
            .or_else(|| inner.get("default"))
            .cloned(),
        nullable: allows_null(schema),
        or_array,
    }
}

/// Whether one of the schema's branches is an array.
fn takes_array(schema: &Value) -> bool {
    ["anyOf", "oneOf"].iter().any(|key| {
        schema
            .get(*key)
            .and_then(Value::as_array)
            .is_some_and(|branches| branches.iter().any(|b| type_name(b) == Some("array")))
    })
}

fn allows_null(schema: &Value) -> bool {
    let is_null = |s: &Value| match s.get("type") {
        Some(Value::String(name)) => name == "null",
        Some(Value::Array(names)) => names.iter().any(|n| n == "null"),
        _ => false,
    };
    is_null(schema)
        || ["anyOf", "oneOf"].iter().any(|key| {
            schema
                .get(*key)
                .and_then(Value::as_array)
                .is_some_and(|branches| branches.iter().any(is_null))
        })
}

impl Field {
    /// `--include-ob`, without the dashes.
    pub fn flag(&self) -> String {
        self.name.replace('_', "-")
    }

    pub fn is_array(&self) -> bool {
        matches!(self.kind, Kind::Array(_))
    }

    /// One local file, or a list of them, uploaded with the operation.
    pub fn is_file(&self) -> bool {
        match &self.kind {
            Kind::File => true,
            Kind::Array(item) => **item == Kind::File,
            _ => false,
        }
    }

    /// Whether `null` or `none` typed for it is no value. For text without choices they are
    /// words like any other, and a file has its own (`upload::CLEAR`).
    pub fn takes_null(&self) -> bool {
        let text = self.kind == Kind::String && self.choices.is_empty();
        self.nullable && !text && !self.is_array() && !self.is_file()
    }

    /// The values it is chosen from, with `null` where it may have none; empty when it is
    /// typed freely.
    pub fn options(&self) -> Vec<String> {
        let mut options = if self.kind == Kind::Boolean {
            vec!["true".to_string(), "false".to_string()]
        } else {
            self.choices.clone()
        };
        if !options.is_empty() && self.takes_null() {
            options.push(NULL.to_string());
        }
        options
    }

    /// A short lowercase English name for the type, shown in help and in the form.
    pub fn type_label(&self) -> String {
        let label = if self.choices.is_empty() {
            label_of(&self.kind, self.format.as_deref())
        } else {
            "choice".to_string()
        };
        if self.takes_null() {
            format!("{label}|{NULL}")
        } else {
            label
        }
    }

    /// Reads what was typed for an array: a JSON array, or items split by commas
    /// ("홍길동, 김철수"), each read as the array's item. Empty pieces are dropped.
    pub fn parse_list(&self, raw: &str) -> Result<Vec<Value>, String> {
        if let Some(items) = json_array(raw) {
            return items;
        }
        raw.split(',')
            .map(str::trim)
            .filter(|piece| !piece.is_empty())
            .map(|piece| self.parse(piece))
            .collect()
    }

    /// Reads one value as typed. Arrays read one item per call.
    pub fn parse(&self, raw: &str) -> Result<Value, String> {
        let kind = match &self.kind {
            Kind::Array(item) => item.as_ref(),
            kind => kind,
        };
        let typed = raw.trim();
        if self.takes_null() && NULL_WORDS.contains(&typed) {
            return Ok(Value::Null);
        }
        if self.or_array {
            if let Some(items) = json_array(raw) {
                return items.map(Value::Array);
            }
        }
        if !self.choices.is_empty() && !self.choices.iter().any(|c| c == raw) {
            return Err(format!(
                "다음 중 하나여야 합니다: {}",
                self.choices.join(", ")
            ));
        }
        let value = parse_kind(kind, raw)?;
        if let Some(n) = value.as_f64() {
            if let Some(min) = self.minimum {
                if n < min {
                    return Err(format!("{} 이상이어야 합니다", trim_number(min)));
                }
            }
            if let Some(max) = self.maximum {
                if n > max {
                    return Err(format!("{} 이하여야 합니다", trim_number(max)));
                }
            }
        }
        Ok(value)
    }
}

/// What was typed as a JSON array (`[3, 4]`), or none when it does not start as one.
fn json_array(raw: &str) -> Option<Result<Vec<Value>, String>> {
    let raw = raw.trim();
    if !raw.starts_with('[') {
        return None;
    }
    Some(match serde_json::from_str(raw) {
        Ok(Value::Array(items)) => Ok(items),
        Ok(_) => Err("JSON 배열이어야 합니다".to_string()),
        Err(err) => Err(format!("JSON 형식이 유효하지 않습니다: {err}")),
    })
}

fn label_of(kind: &Kind, format: Option<&str>) -> String {
    match kind {
        Kind::String if format == Some("uuid") => "id".into(),
        Kind::String if format == Some("date") => "date".into(),
        Kind::String => "text".into(),
        Kind::Integer => "integer".into(),
        Kind::Number => "number".into(),
        Kind::Boolean => "true|false".into(),
        Kind::Json => "json".into(),
        Kind::File => "file".into(),
        Kind::Array(item) => format!("{}[]", label_of(item, None)),
    }
}

fn trim_number(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else {
        n.to_string()
    }
}

fn parse_kind(kind: &Kind, raw: &str) -> Result<Value, String> {
    match kind {
        Kind::String | Kind::File => Ok(Value::String(raw.to_string())),
        Kind::Integer => raw
            .trim()
            .parse::<i64>()
            .map(|n| Value::Number(n.into()))
            .map_err(|_| "정수여야 합니다".to_string()),
        Kind::Number => raw
            .trim()
            .parse::<f64>()
            .ok()
            .and_then(Number::from_f64)
            .map(Value::Number)
            .ok_or_else(|| "숫자여야 합니다".to_string()),
        Kind::Boolean => match raw.trim().to_ascii_lowercase().as_str() {
            "true" | "yes" | "y" | "1" | "예" => Ok(Value::Bool(true)),
            "false" | "no" | "n" | "0" | "아니오" => Ok(Value::Bool(false)),
            _ => Err("true 또는 false여야 합니다".to_string()),
        },
        Kind::Json | Kind::Array(_) => {
            serde_json::from_str(raw).map_err(|err| format!("JSON 형식이 유효하지 않습니다: {err}"))
        }
    }
}

/// Collects typed values into the object sent to the gateway, leaving out what is unset.
pub fn args_object(values: impl IntoIterator<Item = (String, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in values {
        map.insert(key, value);
    }
    Value::Object(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn schema() -> Value {
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "type": "object",
            "properties": {
                "member": { "type": "string", "minLength": 1, "description": "회원 이름 또는 id." },
                "generation": { "type": "integer", "exclusiveMinimum": 0, "maximum": 9007199254740991_i64 },
                "within": { "type": "number", "minimum": 0, "maximum": 20 },
                "include_ob": { "type": "boolean" },
                "status": { "type": "string", "enum": ["present", "late", "absent"] },
                "session": { "type": "string", "format": "uuid" },
                "tags": { "type": "array", "items": { "type": "string" } },
                "note": { "anyOf": [{ "type": "string" }, { "type": "null" }] },
                "members": {
                    "anyOf": [
                        { "minItems": 1, "type": "array", "items": { "type": "string", "minLength": 1 } },
                        { "type": "string", "minLength": 1 }
                    ],
                    "description": "회원 목록."
                },
                "mixed": { "anyOf": [{ "type": "array", "items": { "type": "string" } }, { "type": "integer" }] }
            },
            "required": ["member"],
            "additionalProperties": false
        })
    }

    #[test]
    fn reads_fields_in_order_with_types() {
        let fields = fields(&schema());
        let names: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "member",
                "generation",
                "within",
                "include_ob",
                "status",
                "session",
                "tags",
                "note",
                "members",
                "mixed"
            ]
        );
        assert!(fields[0].required);
        assert!(!fields[1].required);
        assert_eq!(fields[1].kind, Kind::Integer);
        assert_eq!(fields[1].maximum, None, "MAX_SAFE_INTEGER is no real bound");
        assert_eq!(fields[3].flag(), "include-ob");
        assert_eq!(fields[4].choices, ["present", "late", "absent"]);
        assert_eq!(fields[5].type_label(), "id");
        assert_eq!(fields[6].kind, Kind::Array(Box::new(Kind::String)));
        assert_eq!(fields[7].kind, Kind::String);
        assert!(fields[7].nullable && !fields[0].nullable);
    }

    #[test]
    fn parses_values_with_korean_errors() {
        let fields = fields(&schema());
        assert_eq!(fields[1].parse("8"), Ok(json!(8)));
        assert_eq!(fields[1].parse("8기"), Err("정수여야 합니다".into()));
        assert_eq!(fields[2].parse("21"), Err("20 이하여야 합니다".into()));
        assert_eq!(fields[3].parse("false"), Ok(json!(false)));
        assert!(fields[4]
            .parse("결석")
            .unwrap_err()
            .contains("present, late, absent"));
        assert_eq!(fields[6].parse("a"), Ok(json!("a")));
    }

    #[test]
    fn a_list_typed_as_an_array_or_one_string_is_an_array_flag() {
        let fields = fields(&schema());
        let members = &fields[8];
        assert_eq!(members.kind, Kind::Array(Box::new(Kind::String)));
        assert_eq!(members.description.as_deref(), Some("회원 목록."));
        assert_eq!(members.type_label(), "text[]");
        assert_eq!(
            members.parse_list("홍길동, 김철수,,박민수 "),
            Ok(vec![json!("홍길동"), json!("김철수"), json!("박민수")])
        );
        assert_eq!(
            members.parse_list(r#"["홍길동(7)", "김철수"]"#),
            Ok(vec![json!("홍길동(7)"), json!("김철수")])
        );
        assert_eq!(
            fields[9].kind,
            Kind::Json,
            "an array or a number is no list"
        );
        assert_eq!(fields[1].parse_list("x").unwrap_err(), "정수여야 합니다");
    }

    #[test]
    fn a_mix_with_text_is_typed_as_text() {
        let input = json!({
            "type": "object",
            "properties": {
                "numbers": { "anyOf": [
                    { "type": "array", "items": { "type": "integer" }, "minItems": 1 },
                    { "type": "string", "minLength": 1 }
                ] }
            }
        });
        let fields = fields(&input);
        assert_eq!(fields[0].kind, Kind::String);
        assert_eq!(fields[0].parse("3-4").unwrap(), json!("3-4"));
        // The array it also takes, typed as JSON.
        assert_eq!(fields[0].parse("[3, 4]"), Ok(json!([3, 4])));
        assert!(fields[0].parse("[3, 4").unwrap_err().contains("JSON"));
    }

    #[test]
    fn plain_text_that_starts_with_a_bracket_stays_text() {
        let fields = fields(&schema());
        assert!(!fields[0].or_array && !fields[7].or_array);
        assert_eq!(fields[0].parse("[공지] 안내"), Ok(json!("[공지] 안내")));
    }

    #[test]
    fn a_value_that_may_be_null_takes_null_or_none() {
        let input = json!({
            "type": "object",
            "properties": {
                "award_rank": { "anyOf": [
                    { "type": "integer", "minimum": 1, "maximum": 3 },
                    { "type": "null" }
                ] },
                "overnight": { "type": ["boolean", "null"] },
                "count": { "type": "integer" }
            }
        });
        let fields = fields(&input);
        for typed in ["null", "none", " none "] {
            assert_eq!(fields[0].parse(typed), Ok(Value::Null));
            assert_eq!(fields[1].parse(typed), Ok(Value::Null));
        }
        assert_eq!(fields[0].parse("2"), Ok(json!(2)));
        assert_eq!(fields[0].type_label(), "integer|null");
        assert_eq!(fields[1].parse("false"), Ok(json!(false)));
        assert_eq!(fields[1].options(), ["true", "false", "null"]);
        assert_eq!(fields[2].parse("null"), Err("정수여야 합니다".into()));
        assert!(fields[2].options().is_empty());
        // Text may say "none"; it is emptied with an empty value instead.
        let text = self::fields(&schema());
        assert!(text[7].nullable && !text[7].takes_null());
        assert_eq!(text[7].parse("none"), Ok(json!("none")));
    }

    #[test]
    fn a_count_that_zero_clears_takes_zero() {
        let input = json!({
            "type": "object",
            "properties": { "people_count": { "type": "integer", "minimum": 0, "maximum": 1000 } }
        });
        let fields = fields(&input);
        assert_eq!(fields[0].flag(), "people-count");
        assert_eq!(fields[0].parse("0"), Ok(json!(0)));
        assert_eq!(fields[0].parse("5"), Ok(json!(5)));
        assert_eq!(fields[0].parse("-1"), Err("0 이상이어야 합니다".into()));
        assert_eq!(fields[0].parse("1001"), Err("1000 이하여야 합니다".into()));
    }

    #[test]
    fn a_list_of_text_or_integers_is_sent_as_text() {
        let input = json!({
            "type": "object",
            "properties": { "author_positions": {
                "type": "array",
                "items": { "anyOf": [
                    { "type": "string", "pattern": r"^(0|[1-9][0-9]{0,3}\*?)$" },
                    { "type": "integer", "minimum": 0, "maximum": 9999 }
                ] }
            } }
        });
        let fields = fields(&input);
        assert_eq!(fields[0].flag(), "author-positions");
        assert_eq!(fields[0].type_label(), "text[]");
        for typed in ["1*, 3", "1*,3", r#"["1*", "3"]"#] {
            assert_eq!(
                fields[0].parse_list(typed),
                Ok(vec![json!("1*"), json!("3")])
            );
        }
        assert_eq!(fields[0].parse_list("0"), Ok(vec![json!("0")]));
    }

    #[test]
    fn a_date_known_to_the_year_stays_text() {
        let input = json!({
            "type": "object",
            "properties": { "published_on": {
                "type": "string",
                "pattern": r"^(\d{4}(-(0[1-9]|1[0-2])(-(0[1-9]|[12]\d|3[01]))?)?)?$"
            } }
        });
        let fields = fields(&input);
        for typed in ["2024", "2024-10", "2024-10-19", ""] {
            assert_eq!(fields[0].parse(typed), Ok(json!(typed)));
        }
    }
}
