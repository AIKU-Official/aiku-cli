//! A small stand-in for the aiku.kr gateway (the contract's OAuth and ops endpoints), for
//! the integration tests and for trying the binary by hand (`cargo run --example
//! mock_gateway`). All names and data are made up.

#![allow(dead_code)]

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use serde_json::{json, Value};
use tiny_http::{Header, Request, Response, Server};

pub const CATALOG: &str = include_str!("../fixtures/catalog.json");
pub const USER_CODE: &str = "WDJB-MJHT";
pub const ETAG: &str = "\"catalog-v1\"";

#[derive(Debug, Clone)]
pub struct Options {
    /// Pending answers before the device sign-in is approved.
    pub pending_polls: usize,
    /// Answer the first poll with `slow_down`.
    pub slow_down_first: bool,
    /// Refuse the device sign-in instead of approving it.
    pub deny: bool,
    /// The polling interval the device endpoint asks for.
    pub interval: u64,
    pub port: u16,
    /// Token requests answered with a 500 before the endpoint works.
    pub failing_tokens: usize,
    /// Refuse to revoke tokens, with a 503.
    pub failing_revoke: bool,
    /// Answer an operation that is no dry run with a proxy's 502 page, after it ran.
    pub lost_answers: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            pending_polls: 2,
            slow_down_first: false,
            deny: false,
            interval: 1,
            port: 0,
            failing_tokens: 0,
            failing_revoke: false,
            lost_answers: false,
        }
    }
}

#[derive(Debug, Default)]
pub struct State {
    pub polls: usize,
    pub token_requests: usize,
    pub device_forms: Vec<Vec<(String, String)>>,
    pub refreshes: usize,
    pub catalog_requests: usize,
    pub not_modified: usize,
    pub calls: Vec<(String, Value)>,
    pub revoked: Vec<String>,
    pub valid_access: HashSet<String>,
    pub valid_refresh: HashSet<String>,
    /// Files PUT to the fake bucket, in order.
    pub uploads: Vec<Uploaded>,
    issued: usize,
}

/// One PUT to the fake bucket (`/upload/<key>`).
#[derive(Debug, Clone)]
pub struct Uploaded {
    pub key: String,
    pub content_type: Option<String>,
    pub content_length: Option<String>,
    pub authorization: Option<String>,
    pub body: Vec<u8>,
}

impl State {
    fn issue(&mut self) -> Value {
        self.issued += 1;
        let access = format!("access-{}", self.issued);
        let refresh = format!("refresh-{}", self.issued);
        self.valid_access.insert(access.clone());
        self.valid_refresh.insert(refresh.clone());
        json!({
            "access_token": access, "token_type": "Bearer", "expires_in": 3600,
            "refresh_token": refresh, "scope": "ops"
        })
    }
}

pub struct Mock {
    pub url: String,
    pub state: Arc<Mutex<State>>,
    server: Arc<Server>,
    handle: Option<JoinHandle<()>>,
}

impl Mock {
    pub fn start(options: Options) -> Mock {
        let server = Arc::new(Server::http(("127.0.0.1", options.port)).expect("mock binds"));
        let port = server.server_addr().to_ip().expect("ip address").port();
        let state = Arc::new(Mutex::new(State::default()));
        // Tokens a test writes into a credentials file by hand.
        {
            let mut s = state.lock().unwrap();
            s.valid_access.insert("access-0".into());
            s.valid_refresh.insert("refresh-0".into());
        }
        let url = format!("http://127.0.0.1:{port}");
        let handle = {
            let server = server.clone();
            let state = state.clone();
            let base = url.clone();
            std::thread::spawn(move || {
                for request in server.incoming_requests() {
                    handle(request, &state, &options, &base);
                }
            })
        };
        Mock {
            url,
            state,
            server,
            handle: Some(handle),
        }
    }

    pub fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    pub fn stop(mut self) {
        self.server.unblock();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }

    /// Blocks until the process is stopped (for the example binary).
    pub fn wait(mut self) {
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("valid header")
}

fn json_response(status: u16, body: &Value) -> Response<std::io::Cursor<Vec<u8>>> {
    Response::from_string(body.to_string())
        .with_status_code(status)
        .with_header(header("Content-Type", "application/json"))
}

fn error(status: u16, code: &str, detail: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    json_response(
        status,
        &json!({ "error": { "code": code, "detail": detail } }),
    )
}

fn decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("00");
                out.push(u8::from_str_radix(hex, 16).unwrap_or(b'?'));
                i += 2;
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn form(body: &str) -> Vec<(String, String)> {
    body.split('&')
        .filter(|p| !p.is_empty())
        .map(|pair| {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            (decode(k), decode(v))
        })
        .collect()
}

fn field<'a>(form: &'a [(String, String)], key: &str) -> Option<&'a str> {
    form.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

fn bearer(request: &Request) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|h| h.field.equiv("Authorization"))
        .and_then(|h| h.value.as_str().strip_prefix("Bearer ").map(str::to_string))
}

fn handle(mut request: Request, state: &Arc<Mutex<State>>, options: &Options, base: &str) {
    let mut bytes = Vec::new();
    let _ = request.as_reader().read_to_end(&mut bytes);
    let path = request.url().split('?').next().unwrap_or("").to_string();
    let method = request.method().as_str().to_string();
    if method == "PUT" {
        let response = put(&path, bytes, &request, state);
        let _ = request.respond(response);
        return;
    }
    let body = String::from_utf8_lossy(&bytes).into_owned();
    let response = route(&method, &path, &body, &request, state, options, base);
    let _ = request.respond(response);
}

fn header_value(request: &Request, name: &'static str) -> Option<String> {
    request
        .headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str().to_string())
}

/// The fake uploads bucket: a key with `broken` in it is refused, as a bad signature is.
fn put(
    path: &str,
    body: Vec<u8>,
    request: &Request,
    state: &Arc<Mutex<State>>,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let Some(key) = path.strip_prefix("/upload/") else {
        return Response::from_string("").with_status_code(404);
    };
    if key.contains("broken") {
        return Response::from_string("<Error><Code>SignatureDoesNotMatch</Code></Error>")
            .with_status_code(403);
    }
    state.lock().unwrap().uploads.push(Uploaded {
        key: key.to_string(),
        content_type: header_value(request, "Content-Type"),
        content_length: header_value(request, "Content-Length"),
        authorization: header_value(request, "Authorization"),
        body,
    });
    Response::from_string("").with_status_code(200)
}

fn route(
    method: &str,
    path: &str,
    body: &str,
    request: &Request,
    state: &Arc<Mutex<State>>,
    options: &Options,
    base: &str,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let mut s = state.lock().unwrap();
    match (method, path) {
        ("POST", "/api/oauth/device") => {
            let f = form(body);
            if field(&f, "client_id") != Some("aiku-cli") {
                return json_response(401, &json!({ "error": "invalid_client" }));
            }
            s.device_forms.push(f);
            json_response(
                200,
                &json!({
                    "device_code": "device-1",
                    "user_code": USER_CODE,
                    "verification_uri": "https://aiku.kr/cli",
                    "verification_uri_complete": format!("https://aiku.kr/cli?code={USER_CODE}"),
                    "expires_in": 600,
                    "interval": options.interval
                }),
            )
        }
        ("POST", "/api/oauth/token") => {
            s.token_requests += 1;
            if s.token_requests <= options.failing_tokens {
                return json_response(500, &json!({ "error": "server_error" }));
            }
            let f = form(body);
            match field(&f, "grant_type") {
                Some("urn:ietf:params:oauth:grant-type:device_code") => {
                    s.polls += 1;
                    if field(&f, "device_code") != Some("device-1") {
                        return json_response(400, &json!({ "error": "invalid_grant" }));
                    }
                    if options.slow_down_first && s.polls == 1 {
                        return json_response(400, &json!({ "error": "slow_down" }));
                    }
                    if s.polls <= options.pending_polls {
                        return json_response(400, &json!({ "error": "authorization_pending" }));
                    }
                    if options.deny {
                        return json_response(400, &json!({ "error": "access_denied" }));
                    }
                    let tokens = s.issue();
                    json_response(200, &tokens)
                }
                Some("refresh_token") => {
                    let token = field(&f, "refresh_token").unwrap_or("").to_string();
                    if !s.valid_refresh.remove(&token) {
                        return json_response(400, &json!({ "error": "invalid_grant" }));
                    }
                    s.refreshes += 1;
                    let tokens = s.issue();
                    json_response(200, &tokens)
                }
                _ => json_response(400, &json!({ "error": "unsupported_grant_type" })),
            }
        }
        ("POST", "/api/oauth/revoke") => {
            let f = form(body);
            if let Some(token) = field(&f, "token") {
                s.revoked.push(token.to_string());
                if options.failing_revoke {
                    return Response::from_string("").with_status_code(503);
                }
                s.valid_access.remove(token);
                s.valid_refresh.remove(token);
            }
            Response::from_string("").with_status_code(200)
        }
        ("GET", "/api/ops") => {
            if !bearer(request).is_some_and(|t| s.valid_access.contains(&t)) {
                return error(401, "UNAUTHENTICATED", "로그인이 필요합니다.")
                    .with_header(header("WWW-Authenticate", "Bearer realm=\"aiku\""));
            }
            s.catalog_requests += 1;
            let tag = request
                .headers()
                .iter()
                .find(|h| h.field.equiv("If-None-Match"))
                .map(|h| h.value.as_str().to_string());
            if tag.as_deref() == Some(ETAG) {
                s.not_modified += 1;
                return Response::from_string("")
                    .with_status_code(304)
                    .with_header(header("ETag", ETAG));
            }
            let catalog: Value = serde_json::from_str(CATALOG).expect("fixture parses");
            json_response(200, &catalog).with_header(header("ETag", ETAG))
        }
        ("POST", p) if p.starts_with("/api/ops/") => {
            if !bearer(request).is_some_and(|t| s.valid_access.contains(&t)) {
                return error(401, "UNAUTHENTICATED", "로그인이 필요합니다.")
                    .with_header(header("WWW-Authenticate", "Bearer realm=\"aiku\""));
            }
            let name = &p["/api/ops/".len()..];
            let args: Value = serde_json::from_str(body).unwrap_or(Value::Null);
            s.calls.push((name.to_string(), args.clone()));
            if options.lost_answers && args["dry_run"] != json!(true) {
                return Response::from_string("<html>Bad Gateway</html>").with_status_code(502);
            }
            run_op(name, &args, &s, base)
        }
        _ => error(404, "OPS_NOT_FOUND", "없는 주소입니다."),
    }
}

fn members() -> Value {
    json!([
        { "id": "00000000-0000-4000-8000-000000000001", "name": "홍길동", "generation": "7기", "department": "컴퓨터학과", "grade": "시니어" },
        { "id": "00000000-0000-4000-8000-000000000002", "name": "김철수", "generation": "8기", "department": "데이터과학과", "grade": "주니어" },
        { "id": "00000000-0000-4000-8000-000000000003", "name": "이영희", "generation": "8기", "department": "통계학과", "grade": "주니어" },
        { "id": "00000000-0000-4000-8000-000000000004", "name": "홍길순", "generation": "9기", "department": "전기전자공학부", "grade": "주니어" }
    ])
}

fn run_op(
    name: &str,
    args: &Value,
    state: &State,
    base: &str,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let catalog: Value = serde_json::from_str(CATALOG).expect("fixture parses");
    let Some(op) = catalog["operations"]
        .as_array()
        .and_then(|ops| ops.iter().find(|op| op["name"] == name))
    else {
        return error(404, "OPS_NOT_FOUND", "그런 연산은 없습니다.");
    };
    if op["allowed"] == false {
        return error(
            403,
            "OPS_FORBIDDEN",
            "이 연산을 할 권한이 없습니다. 회장단 이상만 할 수 있습니다.",
        );
    }
    if let Some(required) = op["input"]["required"].as_array() {
        for key in required.iter().filter_map(Value::as_str) {
            if args.get(key).is_none() {
                return error(400, "OPS_INVALID_ARGS", &format!("{key}이(가) 필요합니다."));
            }
        }
    }
    if let Some(uploads) = op["uploads"].as_array() {
        return run_upload_op(name, args, uploads, state, base);
    }
    let result = match name {
        "members.find" => {
            let query = args["query"].as_str().unwrap_or("");
            let found: Vec<Value> = members()
                .as_array()
                .unwrap()
                .iter()
                .filter(|m| m["name"].as_str().unwrap_or("").contains(query))
                .map(|m| json!({ "id": m["id"], "name": m["name"], "generation": m["generation"], "department": m["department"] }))
                .collect();
            Value::Array(found)
        }
        "members.get" => {
            if args["member"] == "홍" {
                return error(
                    409,
                    "OPS_AMBIGUOUS",
                    "'홍'인 회원이 여럿입니다: 홍길동(7기), 홍길순(9기). generation을 함께 주세요.",
                );
            }
            json!({
                "name": "홍길동", "generation": "7기", "department": "컴퓨터학과", "grade": "시니어",
                "positions": ["회장"], "linked": { "google": true, "github": false },
                "projects": [
                    { "title": "작은 언어 모델 미세 조정", "season": "26-1", "role": "팀장" },
                    { "title": "캠퍼스 지도 검색", "season": "25-2", "role": null }
                ]
            })
        }
        "members.roster" => members(),
        "recruitment.current" => json!({
            "generation": 10, "announced_from": "2027-02-01",
            "recruiting_start_day": "2027-02-10", "recruiting_close_day": "2027-02-24",
            "recruiting_final_day": "2027-03-03", "announced_until": "2027-03-03",
            "apply_url": "https://aiku.kr/apply"
        }),
        "attendance.set" => {
            json!({ "updated": 1, "session": args["session"], "member": "홍길동", "status": args["status"] })
        }
        "points.add" => {
            let members: Vec<Value> = args["members"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .map(|name| json!({ "id": "00000000-0000-4000-8000-00000000000f", "name": name, "generation": "7기" }))
                .collect();
            let mut result = json!({
                "rule": "운영진 감점", "title": args["title"], "points_each": args["points"],
                "count": members.len(), "members": members,
                "rows_changed": members.len() + 1, "tables": ["point_event_members", "point_events"]
            });
            if args["dry_run"] == true {
                result["dry_run"] = json!(true);
            } else {
                result["dry_run"] = json!(false);
                result["batch"] = json!("00000000-0000-4000-8000-0000000bbbbb");
            }
            result
        }
        "points.reset" => {
            let mut result = json!({
                "through": args["through"], "seasons": ["26-여름", "26-2"], "count": 25,
                "events_removed": 3, "note": "출결과 우수 프로젝트 기록은 그대로 있습니다.",
                "rows_changed": 9, "tables": ["point_event_members", "point_events", "seasons"],
                "dry_run": args["dry_run"] == true
            });
            if args["dry_run"] != true {
                result["batch"] = json!("00000000-0000-4000-8000-0000000ccccc");
            }
            result
        }
        // As the database answers: no batch, since nothing takes it back.
        "history.clear" => json!({
            "count": 42, "rows": 317, "from": "2026-12-01 10:00", "to": "2026-12-23 04:00",
            "tables": [], "note": "다시는 되돌릴 수 없습니다.",
            "dry_run": args["dry_run"] == true
        }),
        "points.entries.add" => {
            json!({ "status": "pending", "detail": "aiku.kr에서 확인을 기다립니다." })
        }
        "todo.list" => json!({ "count": 1, "items": [{
            "type": "slides", "talk": "00000000-0000-4000-8000-00000000dddd",
            "session": "00000000-0000-4000-8000-00000000aaaa", "kind": "seminar",
            "kind_label": "세미나", "number": 12, "title": "12회", "date": "2026-12-10",
        }] }),
        "calendar.link" => json!({ "url": "https://aiku.kr/calendar/0a1b2c.ics" }),
        "calendar.renew" => {
            let note = "기존 주소로 구독한 캘린더는 더 이상 갱신되지 않습니다.";
            if args["dry_run"] == json!(true) {
                json!({ "note": note, "tables": [], "dry_run": true })
            } else {
                json!({ "url": "https://aiku.kr/calendar/3d4e5f.ics", "note": note, "tables": [], "dry_run": false })
            }
        }
        _ => json!([]),
    };
    json_response(200, &json!({ "result": result }))
}

fn content_type(name: &str) -> &'static str {
    match name
        .rsplit('.')
        .next()
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("pdf") => "application/pdf",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        _ => "application/octet-stream",
    }
}

/// An operation with uploads, as the gateway and its SQL function answer it: a dry run
/// gives each item a key and a signed URL (here the fake bucket); the real run checks
/// each item's file is in the bucket with its size.
fn run_upload_op(
    name: &str,
    args: &Value,
    uploads: &[Value],
    state: &State,
    base: &str,
) -> Response<std::io::Cursor<Vec<u8>>> {
    let owner = args["talk"]
        .as_str()
        .or(args["project"].as_str())
        .unwrap_or("x");
    let folder = if name.starts_with("talks.") {
        "talks"
    } else {
        "projects"
    };
    let mut entries = Vec::new();
    let mut names = Vec::new();
    for upload in uploads {
        let arg = upload["arg"].as_str().unwrap_or("");
        let items: Vec<Value> = match &args[arg] {
            Value::Array(items) => items.clone(),
            Value::Null => Vec::new(),
            item => vec![item.clone()],
        };
        for (index, item) in items.iter().enumerate() {
            let (Some(file), Some(bytes)) = (item["name"].as_str(), item["bytes"].as_u64()) else {
                return error(400, "OPS_INVALID_ARGS", "파일은 {name, bytes}로 주세요.");
            };
            names.push(json!(file));
            if args["dry_run"] == true {
                if item.get("path").is_some() {
                    return error(
                        400,
                        "OPS_INVALID_ARGS",
                        "미리보기에는 path를 주지 않습니다.",
                    );
                }
                // As keys.ts: runs of anything but [A-Za-z0-9_.-] become one `-`.
                let mut ascii = String::new();
                for ch in file.chars() {
                    if ch.is_ascii_alphanumeric() || "_.-".contains(ch) {
                        ascii.push(ch);
                    } else if !ascii.ends_with('-') {
                        ascii.push('-');
                    }
                }
                let key = format!("{folder}/{owner}/1797000000000-0123456789abcdef-{ascii}");
                entries.push(json!({
                    "arg": arg, "index": index, "name": file, "bytes": bytes, "path": key,
                    "content_type": content_type(file),
                    "url": format!("{base}/upload/{key}?X-Amz-Signature=secret"),
                    "expires_in": 600
                }));
            } else {
                let Some(path) = item["path"].as_str() else {
                    return error(400, "OPS_INVALID_ARGS", "path가 필요합니다.");
                };
                let there = state
                    .uploads
                    .iter()
                    .any(|u| u.key == path && u.body.len() as u64 == bytes);
                if !there {
                    return error(
                        400,
                        "OPS_INVALID_ARGS",
                        &format!("파일이 아직 올라가지 않았습니다: {file}"),
                    );
                }
            }
        }
    }
    let mut result = json!({
        "operation": name, "files": names,
        "rows_changed": names.len().max(1), "tables": ["session_talk_files"]
    });
    if args["dry_run"] == true {
        result["dry_run"] = json!(true);
        result["uploads"] = Value::Array(entries);
    } else {
        result["dry_run"] = json!(false);
        result["batch"] = json!("00000000-0000-4000-8000-0000000ccccc");
    }
    json_response(200, &json!({ "result": result }))
}
