//! The operations from `GET /api/ops`, cached in `<cache dir>/aiku/catalog.json` with
//! their ETag so `aiku --help` is quick and works without a network.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::CatalogAnswer;
use crate::error::{code, Failure};
use crate::paths;
use crate::schema::{self, Field, Kind};
use crate::session::Session;

/// A cached catalog younger than this is used without asking the gateway.
pub const FRESH_SECS: i64 = 10 * 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Actor {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub generation: Option<String>,
    pub level: String,
    /// `junior`, `senior` or `ob`, with its label (주니어, 시니어, OB).
    #[serde(default)]
    pub grade: Option<String>,
    #[serde(rename = "gradeLabel", default)]
    pub grade_label: Option<String>,
    /// Titles in the generation in office, highest first: 회장, 부회장, then the leads of departments.
    #[serde(default)]
    pub positions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Operation {
    pub name: String,
    #[serde(rename = "toolName", default)]
    pub tool_name: String,
    pub command: Vec<String>,
    pub summary: String,
    #[serde(default)]
    pub capability: String,
    pub risk: String,
    #[serde(default = "yes")]
    pub allowed: bool,
    /// Command lines that run it, shown in the help and on the screen.
    #[serde(default)]
    pub examples: Vec<String>,
    /// Requests in plain Korean it answers; the screen's search reads them too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requests: Vec<String>,
    #[serde(default)]
    pub input: Value,
    /// The arguments that hold files to upload (talk PDFs, project slides and pictures).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uploads: Vec<Upload>,
}

/// An argument whose value is uploaded: on the command line, paths on this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Upload {
    pub arg: String,
    /// A list of files; otherwise one file, or `null` to take the current one away.
    #[serde(default)]
    pub many: bool,
    /// `pdf` or `image`.
    #[serde(default)]
    pub kind: String,
}

fn yes() -> bool {
    true
}

impl Operation {
    pub fn is_write(&self) -> bool {
        self.risk != "read"
    }

    /// `members find`, as typed after `aiku`.
    pub fn words(&self) -> String {
        self.command.join(" ")
    }

    /// The upload this argument holds, if it holds one.
    pub fn upload(&self, arg: &str) -> Option<&Upload> {
        self.uploads.iter().find(|u| u.arg == arg)
    }

    /// The arguments, with the ones that hold uploads typed as files.
    pub fn fields(&self) -> Vec<Field> {
        let mut fields = schema::fields(&self.input);
        for field in &mut fields {
            if let Some(upload) = self.upload(&field.name) {
                field.kind = if upload.many {
                    Kind::Array(Box::new(Kind::File))
                } else {
                    Kind::File
                };
                field.choices.clear();
                field.format = None;
                field.minimum = None;
                field.maximum = None;
            }
        }
        fields
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Catalog {
    pub actor: Actor,
    pub operations: Vec<Operation>,
}

impl Catalog {
    pub fn parse(body: Value) -> Result<Catalog, Failure> {
        let mut catalog: Catalog = serde_json::from_value(body).map_err(|err| {
            Failure::new(
                code::NETWORK,
                format!("연산 목록을 해석할 수 없습니다: {err}"),
            )
        })?;
        // Two or three words each; anything else cannot become a command.
        catalog
            .operations
            .retain(|op| (2..=3).contains(&op.command.len()));
        Ok(catalog)
    }

    pub fn find(&self, name: &str) -> Option<&Operation> {
        self.operations.iter().find(|op| op.name == name)
    }

    pub fn allowed_count(&self) -> usize {
        self.operations.iter().filter(|op| op.allowed).count()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheFile {
    base_url: String,
    member_id: String,
    etag: Option<String>,
    fetched_at: i64,
    catalog: Catalog,
}

fn read_cache(base_url: &str, member_id: &str) -> Option<CacheFile> {
    let text = std::fs::read_to_string(paths::catalog_file()?).ok()?;
    let cache: CacheFile = serde_json::from_str(&text).ok()?;
    (cache.base_url == base_url && cache.member_id == member_id).then_some(cache)
}

fn write_cache(cache: &CacheFile) {
    if let (Some(path), Ok(text)) = (paths::catalog_file(), serde_json::to_vec(cache)) {
        let _ = paths::write_atomic(&path, &text, false);
    }
}

/// The cached catalog for this gateway and member, however old, without the network.
pub fn cached(base_url: &str, member_id: &str) -> Option<Catalog> {
    read_cache(base_url, member_id).map(|cache| cache.catalog)
}

pub fn forget_cache() {
    if let Some(path) = paths::catalog_file() {
        let _ = std::fs::remove_file(path);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// Use a cache younger than `FRESH_SECS` as is; ask the gateway otherwise.
    CacheFirst,
    /// Always ask the gateway (with If-None-Match).
    Revalidate,
}

pub struct Loaded {
    pub catalog: Catalog,
    /// True when the gateway was asked just now (and answered).
    pub checked: bool,
}

/// The catalog for the signed-in member. When the gateway cannot be reached a cached
/// catalog is used, however old; a refused sign-in is never papered over.
pub fn load(session: &mut Session, policy: Policy) -> Result<Loaded, Failure> {
    let base = session.api().base().to_string();
    let member_id = session.member().id.clone();
    let cache = read_cache(&base, &member_id);
    let now = chrono::Utc::now().timestamp();
    if policy == Policy::CacheFirst {
        if let Some(cache) = &cache {
            if now - cache.fetched_at < FRESH_SECS {
                return Ok(Loaded {
                    catalog: cache.catalog.clone(),
                    checked: false,
                });
            }
        }
    }
    let etag = cache.as_ref().and_then(|c| c.etag.clone());
    match session.catalog(etag.as_deref()) {
        Ok(CatalogAnswer::NotModified) if cache.is_some() => {
            let mut cache = cache.expect("checked above");
            cache.fetched_at = now;
            write_cache(&cache);
            session.remember_actor(&cache.catalog.actor);
            Ok(Loaded {
                catalog: cache.catalog,
                checked: true,
            })
        }
        Ok(CatalogAnswer::NotModified) => {
            // A 304 without a cache to match: ask again without the tag.
            match session.catalog(None)? {
                CatalogAnswer::Fresh { etag, body } => store(session, base, member_id, etag, body),
                _ => Err(Failure::new(
                    code::NETWORK,
                    "연산 목록을 조회할 수 없습니다.",
                )),
            }
        }
        Ok(CatalogAnswer::Fresh { etag, body }) => store(session, base, member_id, etag, body),
        Ok(CatalogAnswer::Unauthorized) => Err(Failure::sign_in_again()),
        Err(failure) if failure.code == code::NETWORK => match cache {
            Some(cache) => Ok(Loaded {
                catalog: cache.catalog,
                checked: false,
            }),
            None => Err(failure),
        },
        Err(failure) => Err(failure),
    }
}

fn store(
    session: &mut Session,
    base: String,
    member_id: String,
    etag: Option<String>,
    body: Value,
) -> Result<Loaded, Failure> {
    let catalog = Catalog::parse(body)?;
    session.remember_actor(&catalog.actor);
    // The cache is keyed by the member the catalog was fetched for.
    let member_id = if catalog.actor.id.is_empty() {
        member_id
    } else {
        catalog.actor.id.clone()
    };
    write_cache(&CacheFile {
        base_url: base,
        member_id,
        etag,
        fetched_at: chrono::Utc::now().timestamp(),
        catalog: catalog.clone(),
    });
    Ok(Loaded {
        catalog,
        checked: true,
    })
}

/// The Korean names of the six access levels. "member" is what a gateway from
/// before them says for "general".
pub fn level_label(level: &str) -> &str {
    match level {
        "root" => "루트",
        "presidency" => "회장단",
        "tech" => "기학부장",
        "recruiting" => "리크루팅",
        "general" | "member" => "일반",
        "external" => "외부",
        other => other,
    }
}

/// The Korean names of the three risks.
pub fn risk_label(risk: &str) -> &str {
    match risk {
        "read" => "읽기",
        "low" => "쓰기",
        "high" => "중요한 쓰기",
        other => other,
    }
}

/// What is said of a high-risk operation wherever it is shown or asked about.
pub const HIGH_RISK_NOTE: &str = "실행하면 되돌릴 수 없습니다.";

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn drops_operations_whose_words_cannot_be_a_command() {
        let catalog = Catalog::parse(json!({
            "actor": { "id": "m", "name": "n", "level": "general" },
            "operations": [
                { "name": "a.b", "command": ["a", "b"], "summary": "s", "risk": "read" },
                { "name": "a", "command": ["a"], "summary": "s", "risk": "read" },
                { "name": "a.b.c", "command": ["a", "b", "c"], "summary": "s", "risk": "low", "allowed": false }
            ]
        }))
        .unwrap();
        assert_eq!(catalog.operations.len(), 2);
        assert_eq!(catalog.allowed_count(), 1);
        assert!(catalog.operations[1].is_write());
    }
}
