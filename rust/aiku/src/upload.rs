//! Files sent with an operation (aiku-page's uploads contract): the arguments the
//! catalog names in an operation's `uploads` are paths on this computer. The dry run
//! gets `{name, bytes}` for each and answers with a signed PUT URL per file; after the
//! yes each file goes straight to the uploads bucket, then the real run names them by
//! the `path` the dry run gave.

use std::fs::File;
use std::io::{IsTerminal, Read, Write};
use std::path::PathBuf;

use reqwest::blocking::Body;
use serde_json::{json, Value};

use crate::catalog::Operation;
use crate::error::{code, Failure};

/// Typed for a single file argument that may be `null`: takes the current file away.
pub const CLEAR: &str = "none";

/// A file on this computer, for one item of an upload argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalFile {
    pub arg: String,
    /// The item's place in its list (0 for a single file).
    pub index: usize,
    pub path: PathBuf,
    /// The file name alone, as the bucket key and the site show it.
    pub name: String,
    pub bytes: u64,
}

impl LocalFile {
    fn item(&self) -> Value {
        json!({ "name": self.name, "bytes": self.bytes })
    }
}

/// Where the dry run said to put one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub url: String,
    pub content_type: String,
    /// The object key the real run names.
    pub path: String,
}

/// Reads the files the arguments name and puts `{name, bytes}` in their place. Fails
/// before anything is sent when a file is missing, a folder or unreadable.
pub fn prepare(op: &Operation, args: &mut Value) -> Result<Vec<LocalFile>, Failure> {
    let mut files = Vec::new();
    let Some(map) = args.as_object_mut() else {
        return Ok(files);
    };
    for upload in &op.uploads {
        let Some(value) = map.get_mut(&upload.arg) else {
            continue;
        };
        let wrong = || {
            Failure::new(
                code::USAGE,
                format!(
                    "--{}의 값은 로컬 파일 경로여야 합니다.",
                    upload.arg.replace('_', "-")
                ),
            )
        };
        if upload.many {
            if let Value::String(path) = value {
                *value = Value::Array(vec![Value::String(path.clone())]);
            }
            let Value::Array(items) = value else {
                return Err(wrong());
            };
            for (index, item) in items.iter_mut().enumerate() {
                let Value::String(path) = item else {
                    return Err(wrong());
                };
                let file = local(&upload.arg, index, path)?;
                *item = file.item();
                files.push(file);
            }
        } else {
            match value {
                Value::Null => {}
                Value::String(path) => {
                    let file = local(&upload.arg, 0, path)?;
                    *value = file.item();
                    files.push(file);
                }
                _ => return Err(wrong()),
            }
        }
    }
    Ok(files)
}

fn local(arg: &str, index: usize, raw: &str) -> Result<LocalFile, Failure> {
    let path = PathBuf::from(raw);
    let failed = |detail: String| Failure::new(code::LOCAL, detail);
    let meta = std::fs::metadata(&path).map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            failed(format!("파일이 없습니다: {raw}"))
        } else {
            failed(format!("파일을 읽을 수 없습니다: {raw} ({err})"))
        }
    })?;
    if !meta.is_file() {
        return Err(failed(format!("일반 파일이 아닙니다: {raw}")));
    }
    if meta.len() == 0 {
        return Err(failed(format!("빈 파일은 업로드할 수 없습니다: {raw}")));
    }
    File::open(&path).map_err(|err| failed(format!("파일을 읽을 수 없습니다: {raw} ({err})")))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .ok_or_else(|| failed(format!("파일 이름을 읽을 수 없습니다: {raw}")))?;
    Ok(LocalFile {
        arg: arg.to_string(),
        index,
        path,
        name,
        bytes: meta.len(),
    })
}

/// The dry run's `uploads` entry for each file, matched by `arg` and `index`.
pub fn targets(files: &[LocalFile], plan: &Value) -> Result<Vec<Target>, Failure> {
    let entries = plan
        .get("uploads")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    files
        .iter()
        .map(|file| {
            let missing = || {
                Failure::new(
                    code::UPLOAD,
                    format!(
                        "서버가 업로드 주소를 반환하지 않았습니다: {}. 저장하지 않았습니다.",
                        file.name
                    ),
                )
            };
            let entry = entries
                .iter()
                .find(|e| {
                    e.get("arg").and_then(Value::as_str) == Some(file.arg.as_str())
                        && e.get("index").and_then(Value::as_u64) == Some(file.index as u64)
                })
                .ok_or_else(missing)?;
            let text = |key: &str| {
                entry
                    .get(key)
                    .and_then(Value::as_str)
                    .filter(|t| !t.is_empty())
                    .map(str::to_string)
            };
            Ok(Target {
                url: text("url").ok_or_else(missing)?,
                content_type: text("content_type").ok_or_else(missing)?,
                path: text("path").ok_or_else(missing)?,
            })
        })
        .collect()
}

/// The shortest time, in seconds, the dry run's URLs stay good.
pub fn expires_in(plan: &Value) -> Option<u64> {
    plan.get("uploads")?
        .as_array()?
        .iter()
        .filter_map(|e| e.get("expires_in").and_then(Value::as_u64))
        .min()
}

/// The arguments for the real run: each item with the `path` it was uploaded to.
pub fn with_paths(args: &Value, files: &[LocalFile], targets: &[Target]) -> Value {
    let mut real = args.clone();
    for (file, target) in files.iter().zip(targets) {
        let Some(value) = real.get_mut(&file.arg) else {
            continue;
        };
        let item = match value {
            Value::Array(items) => items.get_mut(file.index),
            other => Some(other),
        };
        if let Some(Value::Object(item)) = item {
            item.insert("path".into(), Value::String(target.path.clone()));
        }
    }
    if let Some(map) = real.as_object_mut() {
        map.insert("dry_run".into(), Value::Bool(false));
    }
    real
}

/// The answer without the signed URLs, which are not for showing.
pub fn without_urls(answer: &Value) -> Value {
    let mut answer = answer.clone();
    if let Some(Value::Array(entries)) = answer.get_mut("uploads") {
        for entry in entries {
            if let Some(map) = entry.as_object_mut() {
                map.remove("url");
            }
        }
    }
    answer
}

/// `1.2 MB`, `340 KB`, `512 B`.
pub fn size_label(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let b = bytes as f64;
    if b >= KB * KB {
        format!("{:.1} MB", b / KB / KB)
    } else if b >= KB {
        format!("{:.0} KB", (b / KB).max(1.0))
    } else {
        format!("{bytes} B")
    }
}

/// Uploads every file in turn, a line each on stderr (with a running percentage on a
/// terminal). Stops at the first failure and names the file.
pub fn put_all(files: &[LocalFile], targets: &[Target]) -> Result<(), Failure> {
    let total = files.len();
    for (n, (file, target)) in files.iter().zip(targets).enumerate() {
        put(file, target, n + 1, total)?;
    }
    let mut err = std::io::stderr();
    let _ = writeln!(err, "파일 {total}개를 업로드했습니다. 저장합니다.");
    Ok(())
}

fn put(file: &LocalFile, target: &Target, n: usize, total: usize) -> Result<(), Failure> {
    let label = format!("{n}/{total}  {}  {}", file.name, size_label(file.bytes));
    let tty = std::io::stderr().is_terminal();
    let failed = |why: String| {
        if tty {
            let _ = write!(std::io::stderr(), "\r\x1b[2K");
        }
        Failure::new(
            code::UPLOAD,
            format!(
                "파일을 업로드하지 못했습니다: {} ({why}). 저장하지 않았습니다.",
                file.name
            ),
        )
    };
    let reader = File::open(&file.path).map_err(|err| failed(err.to_string()))?;
    let progress = Progress {
        inner: reader,
        sent: 0,
        total: file.bytes,
        shown: None,
        label: label.clone(),
        tty,
    };
    let status = crate::api::put_upload(
        &target.url,
        &target.content_type,
        Body::sized(progress, file.bytes),
    )
    .map_err(|err| failed(format!("연결 오류: {err}")))?;
    if !(200..300).contains(&status) {
        return Err(failed(format!("HTTP {status}")));
    }
    let mut err = std::io::stderr();
    if tty {
        let _ = write!(err, "\r\x1b[2K");
    }
    let _ = writeln!(err, "  완료 {label}");
    Ok(())
}

/// Counts what has been read for the request and shows it as a percentage.
struct Progress {
    inner: File,
    sent: u64,
    total: u64,
    shown: Option<u64>,
    label: String,
    tty: bool,
}

impl Read for Progress {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.sent += n as u64;
        if self.tty {
            let percent = self.sent * 100 / self.total.max(1);
            if self.shown != Some(percent) {
                self.shown = Some(percent);
                let _ = write!(
                    std::io::stderr(),
                    "\r\x1b[2K  업로드 중 {}  {percent}%",
                    self.label
                );
            }
        }
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Upload;

    fn op() -> Operation {
        Operation {
            name: "projects.files_set".into(),
            tool_name: "projects_files_set".into(),
            command: vec!["projects".into(), "files-set".into()],
            summary: "s".into(),
            capability: "projects:write".into(),
            risk: "low".into(),
            allowed: true,
            examples: vec![],
            requests: vec![],
            input: json!({}),
            uploads: vec![
                Upload {
                    arg: "presentation".into(),
                    many: false,
                    kind: "pdf".into(),
                },
                Upload {
                    arg: "images_add".into(),
                    many: true,
                    kind: "image".into(),
                },
            ],
        }
    }

    #[test]
    fn local_paths_become_items_and_paths_come_back_from_the_plan() {
        let dir = tempfile::tempdir().unwrap();
        let slides = dir.path().join("slides.pdf");
        let photo = dir.path().join("photo one.png");
        std::fs::write(&slides, b"%PDF-1.7 hello").unwrap();
        std::fs::write(&photo, [0u8, 255, 1, 2]).unwrap();
        let mut args = json!({
            "project": "p-1",
            "presentation": slides.to_str().unwrap(),
            "images_add": photo.to_str().unwrap(),
        });
        let files = prepare(&op(), &mut args).unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(
            args,
            json!({
                "project": "p-1",
                "presentation": { "name": "slides.pdf", "bytes": 14 },
                "images_add": [{ "name": "photo one.png", "bytes": 4 }],
            })
        );
        let plan = json!({ "dry_run": true, "uploads": [
            { "arg": "images_add", "index": 0, "name": "photo one.png", "bytes": 4,
              "path": "projects/p-1/2-b-photo-one.png", "content_type": "image/png",
              "url": "https://bucket/2?sig", "expires_in": 600 },
            { "arg": "presentation", "index": 0, "name": "slides.pdf", "bytes": 14,
              "path": "projects/p-1/1-a-slides.pdf", "content_type": "application/pdf",
              "url": "https://bucket/1?sig", "expires_in": 300 }
        ]});
        let targets = targets(&files, &plan).unwrap();
        assert_eq!(targets[0].url, "https://bucket/1?sig");
        assert_eq!(expires_in(&plan), Some(300));
        let real = with_paths(&args, &files, &targets);
        assert_eq!(real["presentation"]["path"], "projects/p-1/1-a-slides.pdf");
        assert_eq!(
            real["images_add"][0]["path"],
            "projects/p-1/2-b-photo-one.png"
        );
        assert_eq!(real["dry_run"], false);
        assert!(!without_urls(&plan).to_string().contains("https://bucket"));
        assert!(targets_fail_without(&files));
    }

    fn targets_fail_without(files: &[LocalFile]) -> bool {
        targets(files, &json!({ "uploads": [] }))
            .is_err_and(|f| f.code == code::UPLOAD && f.detail.contains("slides.pdf"))
    }

    #[test]
    fn missing_files_folders_and_null() {
        let dir = tempfile::tempdir().unwrap();
        let mut args = json!({ "presentation": null, "images_add": [dir.path().join("nope.png").to_str().unwrap()] });
        let failure = prepare(&op(), &mut args).unwrap_err();
        assert_eq!(failure.code, code::LOCAL);
        assert!(failure.detail.contains("파일이 없습니다"), "{failure:?}");
        let mut args = json!({ "presentation": dir.path().to_str().unwrap() });
        let failure = prepare(&op(), &mut args).unwrap_err();
        assert!(
            failure.detail.contains("일반 파일이 아닙니다"),
            "{failure:?}"
        );
        let mut args = json!({ "presentation": null });
        assert!(prepare(&op(), &mut args).unwrap().is_empty());
        assert_eq!(args, json!({ "presentation": null }));
        let mut args = json!({ "presentation": { "name": "a.pdf" } });
        assert_eq!(prepare(&op(), &mut args).unwrap_err().code, code::USAGE);
    }

    #[test]
    fn sizes_read_plainly() {
        assert_eq!(size_label(512), "512 B");
        assert_eq!(size_label(340 * 1024), "340 KB");
        assert_eq!(size_label(1_258_291), "1.2 MB");
    }
}
