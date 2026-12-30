//! HTTP to the gateway: the OAuth endpoints (contract section 1) and the operations
//! (section 2). No state here; `session` holds the tokens.

use std::time::Duration;

use reqwest::blocking::{Body, Client, Response};
use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, ETAG, IF_NONE_MATCH};
use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::Value;

use crate::error::{code, Failure};

pub const CLIENT_ID: &str = "aiku-cli";

/// How long one token request may take. A refresh is tried twice, and both must fit in the
/// 30 seconds in which the server still takes a refresh token it has already exchanged.
const TOKEN_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone)]
pub struct Api {
    base: String,
    http: Client,
}

/// `POST /api/oauth/device`.
#[derive(Debug, Clone, Deserialize)]
pub struct DeviceStart {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    #[serde(default)]
    pub verification_uri_complete: Option<String>,
    #[serde(default = "default_expires_in")]
    pub expires_in: u64,
    #[serde(default = "default_interval")]
    pub interval: u64,
}

fn default_expires_in() -> u64 {
    600
}

fn default_interval() -> u64 {
    5
}

/// `POST /api/oauth/token` on success.
#[derive(Debug, Clone, Deserialize)]
pub struct Tokens {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default = "default_token_life")]
    pub expires_in: i64,
}

fn default_token_life() -> i64 {
    3600
}

/// What the token endpoint said: tokens, or an RFC 6749 / RFC 8628 error code.
#[derive(Debug, Clone)]
pub enum TokenAnswer {
    Tokens(Tokens),
    Error {
        error: String,
        description: Option<String>,
    },
}

/// `GET /api/ops` with `If-None-Match`.
#[derive(Debug)]
pub enum CatalogAnswer {
    Fresh { etag: Option<String>, body: Value },
    NotModified,
    Unauthorized,
}

/// `POST /api/ops/{name}`.
#[derive(Debug)]
pub enum CallAnswer {
    Result(Value),
    Unauthorized,
    Failed(Failure),
}

impl Api {
    pub fn new(base: &str) -> Self {
        let http = Client::builder()
            .user_agent(user_agent())
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(60))
            .build()
            .expect("the HTTP client builds with static settings");
        Api {
            base: base.trim_end_matches('/').to_string(),
            http,
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    pub fn start_device(&self) -> Result<DeviceStart, Failure> {
        let device_name = device_name();
        let response = self
            .http
            .post(self.url("/api/oauth/device"))
            .header(ACCEPT, "application/json")
            .form(&[
                ("client_id", CLIENT_ID),
                ("scope", "ops"),
                ("device_name", device_name.as_str()),
            ])
            .send()
            .map_err(Failure::network)?;
        let status = response.status();
        let body = read_json(response)?;
        if !status.is_success() {
            let error = body.get("error").and_then(Value::as_str).unwrap_or("");
            return Err(Failure::new(
                code::LOGIN_FAILED,
                format!(
                    "로그인을 시작할 수 없습니다 (HTTP {}, {error}).",
                    status.as_u16()
                ),
            ));
        }
        serde_json::from_value(body).map_err(|err| {
            Failure::new(
                code::NETWORK,
                format!("로그인 응답을 해석할 수 없습니다: {err}"),
            )
        })
    }

    /// Asks for tokens. `TokenAnswer::Error` is the server's decision (400 or 401); a server
    /// that could not decide (5xx, 429) is a `code::NETWORK` failure, which says nothing
    /// about the sign-in.
    pub fn token(&self, form: &[(&str, &str)]) -> Result<TokenAnswer, Failure> {
        let response = self
            .http
            .post(self.url("/api/oauth/token"))
            .timeout(TOKEN_TIMEOUT)
            .header(ACCEPT, "application/json")
            .form(form)
            .send()
            .map_err(Failure::network)?;
        let status = response.status();
        if !status.is_success()
            && !matches!(status, StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED)
        {
            return Err(Failure::unavailable(status.as_u16()));
        }
        let body = read_json(response)?;
        if status.is_success() {
            let tokens: Tokens = serde_json::from_value(body).map_err(|err| {
                Failure::new(
                    code::NETWORK,
                    format!("토큰 응답을 해석할 수 없습니다: {err}"),
                )
            })?;
            return Ok(TokenAnswer::Tokens(tokens));
        }
        let error = body
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("server_error")
            .to_string();
        let description = body
            .get("error_description")
            .and_then(Value::as_str)
            .map(str::to_string);
        Ok(TokenAnswer::Error { error, description })
    }

    /// RFC 7009: 200 whether or not the token was known, so any other status says that it
    /// was not revoked.
    pub fn revoke(&self, token: &str) -> Result<(), Failure> {
        let response = self
            .http
            .post(self.url("/api/oauth/revoke"))
            .form(&[("token", token), ("client_id", CLIENT_ID)])
            .send()
            .map_err(Failure::network)?;
        let status = response.status();
        if !status.is_success() {
            return Err(Failure::unavailable(status.as_u16()));
        }
        Ok(())
    }

    pub fn catalog(&self, token: &str, etag: Option<&str>) -> Result<CatalogAnswer, Failure> {
        let mut request = self
            .http
            .get(self.url("/api/ops"))
            .header(ACCEPT, "application/json")
            .header(AUTHORIZATION, format!("Bearer {token}"));
        if let Some(etag) = etag {
            request = request.header(IF_NONE_MATCH, etag);
        }
        let response = request.send().map_err(Failure::network)?;
        match response.status() {
            StatusCode::NOT_MODIFIED => Ok(CatalogAnswer::NotModified),
            StatusCode::UNAUTHORIZED => Ok(CatalogAnswer::Unauthorized),
            status if status.is_success() => {
                let etag = response
                    .headers()
                    .get(ETAG)
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_string);
                Ok(CatalogAnswer::Fresh {
                    etag,
                    body: read_json(response)?,
                })
            }
            status => {
                let body = read_json(response).unwrap_or(Value::Null);
                Err(Failure::from_body(status.as_u16(), &body))
            }
        }
    }

    /// Runs one operation. A request that never left is a `code::NETWORK` failure. One that
    /// was sent and got no answer of the gateway's own (a time-out, a proxy's page, an
    /// answer cut short) is `code::UNANSWERED`: a write may have been saved by then.
    pub fn call(&self, token: &str, name: &str, args: &Value) -> Result<CallAnswer, Failure> {
        let response = self
            .http
            .post(self.url(&format!("/api/ops/{name}")))
            .header(ACCEPT, "application/json")
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .json(args)
            .send()
            .map_err(|err| {
                if err.is_connect() || err.is_builder() {
                    Failure::network(err)
                } else {
                    Failure::unanswered(err)
                }
            })?;
        let status = response.status();
        if status == StatusCode::UNAUTHORIZED {
            return Ok(CallAnswer::Unauthorized);
        }
        let body = read_json(response).unwrap_or(Value::Null);
        if status.is_success() {
            if let Some(result) = body.get("result") {
                return Ok(CallAnswer::Result(result.clone()));
            }
        }
        let mut failure = Failure::from_body(status.as_u16(), &body);
        if failure.code == code::NETWORK && (status.is_success() || status.is_server_error()) {
            failure.code = code::UNANSWERED.to_string();
        }
        Ok(CallAnswer::Failed(failure))
    }
}

/// `PUT` of a file to a signed upload URL (the uploads bucket, not the gateway: no token
/// goes with it). The body streams from disk; a sized body sends its Content-Length.
/// Answers the HTTP status.
pub fn put_upload(url: &str, content_type: &str, body: Body) -> Result<u16, reqwest::Error> {
    // A large file on a slow line takes longer than the gateway's 60 seconds.
    let http = Client::builder()
        .user_agent(user_agent())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30 * 60))
        .build()?;
    let response = http
        .put(url)
        .header(CONTENT_TYPE, content_type)
        .body(body)
        .send()?;
    Ok(response.status().as_u16())
}

fn read_json(response: Response) -> Result<Value, Failure> {
    let status = response.status().as_u16();
    let text = response.text().map_err(Failure::network)?;
    if text.trim().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(&text).map_err(|_| {
        Failure::new(
            code::NETWORK,
            format!("서버가 JSON이 아닌 응답을 반환했습니다 (HTTP {status})."),
        )
    })
}

fn user_agent() -> String {
    format!(
        "aiku-cli/{} ({}; {})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

/// What `/cli` shows as the device asking to connect: the computer's name and the
/// tool's version, "chan-macbook (aiku 0.1.0)", so the member can tell it is theirs.
pub fn device_name() -> String {
    let host = gethostname::gethostname()
        .to_string_lossy()
        .trim()
        .to_string();
    let host = host.strip_suffix(".local").unwrap_or(&host).to_string();
    let version = env!("CARGO_PKG_VERSION");
    if host.is_empty() {
        format!("aiku {version} ({})", std::env::consts::OS)
    } else {
        format!("{host} (aiku {version})")
    }
}
